//! Native Windows output: a WASAPI stream on the default render endpoint.
//!
//! The COM interfaces are declared by hand below: each vtable is a #[repr(C)] struct of
//! function pointers in the order of `<mmdeviceapi.h>` and `<audioclient.h>`, and the wave
//! format structs mirror `<mmreg.h>` (packed to one byte, as `<mmsystem.h>` declares them).
//! Their sizes are asserted at compile time.
//!
//! A dedicated render thread owns every COM object. It opens the stream (exclusive mode when
//! `LUMINA_AUDIO_EXCLUSIVE=1`, as CHUNITHM does, else shared mode), pre-fills the buffer,
//! starts it and then renders one buffer per device event until the [`Stream`] is dropped.

use super::{Mixer, OUTPUT_RATE};
use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread::JoinHandle;

// ---- Win32 ----

type Hresult = i32;
type Handle = *mut c_void;

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> Hresult;
    fn CoUninitialize();
    fn CoCreateInstance(
        clsid: *const Guid,
        outer: *mut c_void,
        context: u32,
        iid: *const Guid,
        out: *mut *mut c_void,
    ) -> Hresult;
    fn CoTaskMemFree(p: *mut c_void);
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(
        attributes: *mut c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> Handle;
    fn SetEvent(event: Handle) -> i32;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn CloseHandle(handle: Handle) -> i32;
}

#[link(name = "avrt")]
unsafe extern "system" {
    fn AvSetMmThreadCharacteristicsW(task: *const u16, index: *mut u32) -> Handle;
    fn AvRevertMmThreadCharacteristics(handle: Handle) -> i32;
}

const COINIT_MULTITHREADED: u32 = 0;
/// `CLSCTX_ALL`.
const CLSCTX_ALL: u32 = 0x17;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_FAILED: u32 = u32::MAX;
/// How long the render thread waits for a device event before counting a stall.
const WAIT_MS: u32 = 2000;

/// `eRender` and `eConsole`.
const E_RENDER: i32 = 0;
const E_CONSOLE: i32 = 0;

const AUDCLNT_SHAREMODE_SHARED: i32 = 0;
const AUDCLNT_SHAREMODE_EXCLUSIVE: i32 = 1;
const AUDCLNT_STREAMFLAGS_EVENTCALLBACK: u32 = 0x0004_0000;
const AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY: u32 = 0x0800_0000;
const AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM: u32 = 0x8000_0000;
const AUDCLNT_E_DEVICE_INVALIDATED: Hresult = 0x8889_0004_u32 as i32;
const AUDCLNT_E_DEVICE_IN_USE: Hresult = 0x8889_000A_u32 as i32;
const AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED: Hresult = 0x8889_000E_u32 as i32;
const AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED: Hresult = 0x8889_0019_u32 as i32;

const WAVE_FORMAT_PCM: u16 = 1;
const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
/// `SPEAKER_FRONT_LEFT | SPEAKER_FRONT_RIGHT`.
const STEREO_MASK: u32 = 0x3;
/// Bytes of `WAVEFORMATEXTENSIBLE` after its `WAVEFORMATEX` header.
const EXTENSIBLE_EXTRA: u16 = 22;

/// The game's exclusive-mode buffer: 600 frames (12.5 ms) at 48 kHz, in 100 ns units.
const EXCLUSIVE_DURATION: i64 = 125_000;

/// `REFERENCE_TIME` ticks (100 ns) in a second.
const HUNDRED_NANOSECONDS_PER_SECOND: f64 = 10_000_000.;
/// `REFERENCE_TIME` ticks (100 ns) in a millisecond.
const HUNDRED_NANOSECONDS_PER_MILLISECOND: f64 = 10_000.;
const MILLISECONDS_PER_SECOND: f64 = 1000.;

/// Marks a stream latency that WASAPI has not reported.
const UNKNOWN_LATENCY: i64 = -1;
/// Bytes of one packed 24-bit sample.
const I24_BYTES: usize = 3;

/// `"Pro Audio"`, the MMCSS task for the render thread, NUL-terminated UTF-16.
const PRO_AUDIO: [u16; 10] = wide("Pro Audio");

/// ASCII `s` as NUL-terminated UTF-16; `N` is its length plus one.
const fn wide<const N: usize>(s: &str) -> [u16; N] {
    let bytes = s.as_bytes();
    assert!(bytes.len() + 1 == N);
    let mut out = [0; N];
    let mut i = 0;
    while i < bytes.len() {
        out[i] = bytes[i] as u16;
        i += 1;
    }
    out
}

/// A Win32 `GUID`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

impl Guid {
    /// The GUID written `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` as one 128-bit number.
    const fn new(v: u128) -> Self {
        /// Bit positions of the first three groups in the 128-bit number.
        const FIRST_FIELD_SHIFT: u32 = 96;
        const SECOND_FIELD_SHIFT: u32 = 80;
        const THIRD_FIELD_SHIFT: u32 = 64;
        Self {
            data1: (v >> FIRST_FIELD_SHIFT) as u32,
            data2: (v >> SECOND_FIELD_SHIFT) as u16,
            data3: (v >> THIRD_FIELD_SHIFT) as u16,
            data4: (v as u64).to_be_bytes(),
        }
    }
}

const CLSID_MM_DEVICE_ENUMERATOR: Guid = Guid::new(0xBCDE0395_E52F_467C_8E3D_C4579291692E);
const IID_IMM_DEVICE_ENUMERATOR: Guid = Guid::new(0xA95664D2_9614_4F35_A746_DE8DB63617E6);
const IID_IMM_DEVICE: Guid = Guid::new(0xD666063F_1587_4E43_81F1_B948E807363F);
const IID_IAUDIO_CLIENT: Guid = Guid::new(0x1CB9AD4C_DBFA_4C32_B178_C2F568A703B2);
const IID_IAUDIO_CLIENT3: Guid = Guid::new(0x7ED4EE07_8E67_4CD4_8C1A_2B7A5987AD42);
const IID_IAUDIO_RENDER_CLIENT: Guid = Guid::new(0xF294ACFC_3146_4483_A7BF_ADDCA7C260E2);
const KSDATAFORMAT_SUBTYPE_PCM: Guid = Guid::new(0x00000001_0000_0010_8000_00AA00389B71);
const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: Guid = Guid::new(0x00000003_0000_0010_8000_00AA00389B71);

/// `WAVEFORMATEX`.
#[repr(C, packed(1))]
#[derive(Clone, Copy)]
struct WaveFormatEx {
    format_tag: u16,
    channels: u16,
    samples_per_sec: u32,
    avg_bytes_per_sec: u32,
    block_align: u16,
    bits_per_sample: u16,
    cb_size: u16,
}

/// `WAVEFORMATEXTENSIBLE`.
#[repr(C, packed(1))]
#[derive(Clone, Copy)]
struct WaveFormatExtensible {
    format: WaveFormatEx,
    valid_bits_per_sample: u16,
    channel_mask: u32,
    sub_format: Guid,
}

impl WaveFormatExtensible {
    /// Interleaved stereo at `rate`: `bits`-wide containers holding `valid` bits, float or PCM.
    const fn stereo(rate: u32, bits: u16, valid: u16, float: bool) -> Self {
        let block_align = 2 * bits / 8;
        Self {
            format: WaveFormatEx {
                format_tag: WAVE_FORMAT_EXTENSIBLE,
                channels: 2,
                samples_per_sec: rate,
                avg_bytes_per_sec: rate * block_align as u32,
                block_align,
                bits_per_sample: bits,
                cb_size: EXTENSIBLE_EXTRA,
            },
            valid_bits_per_sample: valid,
            channel_mask: STEREO_MASK,
            sub_format: if float {
                KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
            } else {
                KSDATAFORMAT_SUBTYPE_PCM
            },
        }
    }

    fn as_ptr(&self) -> *const WaveFormatEx {
        ptr::from_ref(self).cast()
    }
}

// ---- COM interfaces ----

/// A vtable slot this backend never calls.
type Unused = unsafe extern "system" fn();
type This = *mut c_void;

/// `IUnknown`.
#[repr(C)]
struct IUnknownVtbl {
    query_interface: unsafe extern "system" fn(This, *const Guid, *mut *mut c_void) -> Hresult,
    add_ref: unsafe extern "system" fn(This) -> u32,
    release: unsafe extern "system" fn(This) -> u32,
}

/// `IMMDeviceEnumerator`.
#[repr(C)]
struct IMMDeviceEnumeratorVtbl {
    base: IUnknownVtbl,
    _enum_audio_endpoints: Unused,
    get_default_audio_endpoint:
        unsafe extern "system" fn(This, i32, i32, *mut *mut c_void) -> Hresult,
    _get_device: Unused,
    _register_endpoint_notification_callback: Unused,
    _unregister_endpoint_notification_callback: Unused,
}

/// `IMMDevice`.
#[repr(C)]
struct IMMDeviceVtbl {
    base: IUnknownVtbl,
    activate: unsafe extern "system" fn(
        This,
        *const Guid,
        u32,
        *const c_void,
        *mut *mut c_void,
    ) -> Hresult,
    _open_property_store: Unused,
    _get_id: Unused,
    _get_state: Unused,
}

/// `IAudioClient`.
#[repr(C)]
struct IAudioClientVtbl {
    base: IUnknownVtbl,
    initialize: unsafe extern "system" fn(
        This,
        i32,
        u32,
        i64,
        i64,
        *const WaveFormatEx,
        *const Guid,
    ) -> Hresult,
    get_buffer_size: unsafe extern "system" fn(This, *mut u32) -> Hresult,
    get_stream_latency: unsafe extern "system" fn(This, *mut i64) -> Hresult,
    get_current_padding: unsafe extern "system" fn(This, *mut u32) -> Hresult,
    _is_format_supported: Unused,
    get_mix_format: unsafe extern "system" fn(This, *mut *mut WaveFormatEx) -> Hresult,
    _get_device_period: Unused,
    start: unsafe extern "system" fn(This) -> Hresult,
    stop: unsafe extern "system" fn(This) -> Hresult,
    _reset: Unused,
    set_event_handle: unsafe extern "system" fn(This, Handle) -> Hresult,
    get_service: unsafe extern "system" fn(This, *const Guid, *mut *mut c_void) -> Hresult,
}

/// `IAudioClient3` (through `IAudioClient2`).
#[repr(C)]
struct IAudioClient3Vtbl {
    client: IAudioClientVtbl,
    _is_offload_capable: Unused,
    _set_client_properties: Unused,
    _get_buffer_size_limits: Unused,
    get_shared_mode_engine_period: unsafe extern "system" fn(
        This,
        *const WaveFormatEx,
        *mut u32,
        *mut u32,
        *mut u32,
        *mut u32,
    ) -> Hresult,
    _get_current_shared_mode_engine_period: Unused,
    initialize_shared_audio_stream:
        unsafe extern "system" fn(This, u32, u32, *const WaveFormatEx, *const Guid) -> Hresult,
}

/// `IAudioRenderClient`.
#[repr(C)]
struct IAudioRenderClientVtbl {
    base: IUnknownVtbl,
    get_buffer: unsafe extern "system" fn(This, u32, *mut *mut u8) -> Hresult,
    release_buffer: unsafe extern "system" fn(This, u32, u32) -> Hresult,
}

const _: () = {
    const P: usize = size_of::<usize>();
    assert!(size_of::<Guid>() == 16);
    assert!(size_of::<WaveFormatEx>() == 18);
    assert!(size_of::<WaveFormatExtensible>() == 40);
    assert!(std::mem::offset_of!(WaveFormatExtensible, sub_format) == 24);
    assert!(size_of::<IUnknownVtbl>() == 3 * P);
    assert!(size_of::<IMMDeviceEnumeratorVtbl>() == 8 * P);
    assert!(size_of::<IMMDeviceVtbl>() == 7 * P);
    assert!(size_of::<IAudioClientVtbl>() == 15 * P);
    assert!(std::mem::offset_of!(IAudioClientVtbl, get_service) == 14 * P);
    assert!(size_of::<IAudioClient3Vtbl>() == 21 * P);
    assert!(std::mem::offset_of!(IAudioClient3Vtbl, initialize_shared_audio_stream) == 20 * P);
    assert!(size_of::<IAudioRenderClientVtbl>() == 5 * P);
};

/// A COM vtable type.
///
/// # Safety
/// The type must be `#[repr(C)]` and begin with the `IUnknown` slots, and `IID` must name the
/// interface it lays out.
unsafe trait Interface {
    const IID: Guid;
}

// SAFETY: each vtable below is #[repr(C)], starts with IUnknownVtbl and matches its IID.
unsafe impl Interface for IMMDeviceEnumeratorVtbl {
    const IID: Guid = IID_IMM_DEVICE_ENUMERATOR;
}
// SAFETY: as above.
unsafe impl Interface for IMMDeviceVtbl {
    const IID: Guid = IID_IMM_DEVICE;
}
// SAFETY: as above.
unsafe impl Interface for IAudioClientVtbl {
    const IID: Guid = IID_IAUDIO_CLIENT;
}
// SAFETY: as above.
unsafe impl Interface for IAudioClient3Vtbl {
    const IID: Guid = IID_IAUDIO_CLIENT3;
}
// SAFETY: as above.
unsafe impl Interface for IAudioRenderClientVtbl {
    const IID: Guid = IID_IAUDIO_RENDER_CLIENT;
}

/// An owned COM interface pointer, released on drop.
struct Com<V: Interface>(NonNull<*const V>);

impl<V: Interface> Com<V> {
    /// Takes ownership of one reference to the interface `V` at `p`.
    ///
    /// # Safety
    /// `p` must be null or a live `V` interface pointer whose reference the caller hands over.
    unsafe fn from_raw(p: *mut c_void) -> Option<Self> {
        NonNull::new(p.cast()).map(Self)
    }

    /// The object pointer, passed as `this`.
    fn this(&self) -> This {
        self.0.as_ptr().cast()
    }

    /// The interface's vtable.
    fn vtbl(&self) -> &V {
        // SAFETY: a live interface pointer points at its vtable pointer, valid while referenced.
        unsafe { &**self.0.as_ptr() }
    }

    /// Reinterprets the pointer as its base interface `U`.
    ///
    /// # Safety
    /// `U` must be a base interface of `V`, so that `V`'s vtable begins with `U`'s.
    unsafe fn into_base<U: Interface>(self) -> Com<U> {
        let base = Com(self.0.cast());
        std::mem::forget(self);
        base
    }
}

impl<V: Interface> Drop for Com<V> {
    fn drop(&mut self) {
        let this = self.this();
        // SAFETY: every COM vtable begins with IUnknown; this releases the one owned reference.
        unsafe { ((*self.0.as_ptr().cast::<*const IUnknownVtbl>().read()).release)(this) };
    }
}

/// Calls `out`-style COM creation and wraps the result.
///
/// # Safety
/// `f` must store either null or an owned `V` interface pointer in its argument.
unsafe fn create<V: Interface>(f: impl FnOnce(*mut *mut c_void) -> Hresult) -> Option<Com<V>> {
    let mut p = ptr::null_mut();
    if f(&raw mut p) < 0 {
        return None;
    }
    // SAFETY: on success `f` produced an owned `V` pointer, per the caller.
    unsafe { Com::from_raw(p) }
}

/// The default console render endpoint.
fn default_device() -> Option<Com<IMMDeviceVtbl>> {
    // SAFETY: CoCreateInstance and GetDefaultAudioEndpoint write owned pointers of the requested
    // interfaces on success.
    unsafe {
        let enumerator: Com<IMMDeviceEnumeratorVtbl> = create(|out| {
            CoCreateInstance(
                &CLSID_MM_DEVICE_ENUMERATOR,
                ptr::null_mut(),
                CLSCTX_ALL,
                &IID_IMM_DEVICE_ENUMERATOR,
                out,
            )
        })?;
        create(|out| {
            (enumerator.vtbl().get_default_audio_endpoint)(
                enumerator.this(),
                E_RENDER,
                E_CONSOLE,
                out,
            )
        })
    }
}

/// A fresh, uninitialized client of interface `V` on `device`.
fn activate<V: Interface>(device: &Com<IMMDeviceVtbl>) -> Option<Com<V>> {
    // SAFETY: Activate writes an owned pointer of the requested interface on success.
    unsafe {
        create(|out| (device.vtbl().activate)(device.this(), &V::IID, CLSCTX_ALL, ptr::null(), out))
    }
}

// ---- Formats ----

/// How one sample is stored in the device buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sample {
    F32,
    I16,
    /// Packed three-byte samples.
    I24,
    /// 32-bit containers, also used for 24 valid bits (left-justified, low byte ignored).
    I32,
}

impl Sample {
    const fn bytes(self) -> usize {
        match self {
            Self::I16 => 2,
            Self::I24 => I24_BYTES,
            Self::F32 | Self::I32 => 4,
        }
    }

    /// Writes `s` into `dst`, which is [`Sample::bytes`] long, with CRI's conversions.
    fn put(self, dst: &mut [u8], s: f32) {
        match self {
            Self::F32 => dst.copy_from_slice(&s.to_le_bytes()),
            Self::I16 => dst.copy_from_slice(&super::sample_to_i16(s).to_le_bytes()),
            Self::I24 => dst.copy_from_slice(&super::sample_to_i24(s).to_le_bytes()[..I24_BYTES]),
            // CRI's 24-in-32 layout: the 24-bit value shifted into the top bytes.
            Self::I32 => dst.copy_from_slice(&(super::sample_to_i24(s) << 8).to_le_bytes()),
        }
    }
}

/// The negotiated buffer layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    sample: Sample,
    channels: usize,
    /// Bytes per frame.
    block: usize,
    rate: u32,
}

impl Layout {
    /// The layout of `f`, or `None` for a sample format this backend cannot write.
    fn of(f: &WaveFormatExtensible) -> Option<Self> {
        let head = f.format;
        let (tag, bits) = (head.format_tag, head.bits_per_sample);
        let sub = (tag == WAVE_FORMAT_EXTENSIBLE && head.cb_size >= EXTENSIBLE_EXTRA)
            .then_some(f.sub_format);
        let float = tag == WAVE_FORMAT_IEEE_FLOAT || sub == Some(KSDATAFORMAT_SUBTYPE_IEEE_FLOAT);
        let pcm = tag == WAVE_FORMAT_PCM || sub == Some(KSDATAFORMAT_SUBTYPE_PCM);
        let sample = match (float, pcm, bits) {
            (true, _, 32) => Sample::F32,
            (_, true, 16) => Sample::I16,
            (_, true, 24) => Sample::I24,
            (_, true, 32) => Sample::I32,
            _ => return None,
        };
        let channels = usize::from(head.channels);
        let block = usize::from(head.block_align);
        (channels > 0 && block == channels * sample.bytes() && head.samples_per_sec > 0).then_some(
            Self {
                sample,
                channels,
                block,
                rate: head.samples_per_sec,
            },
        )
    }

    /// Renders `data.len() / block` frames: one mixer period.
    fn fill(&self, mixer: &mut Mixer, data: &mut [u8]) {
        if self.sample == Sample::F32 && self.channels == 2 && self.rate == OUTPUT_RATE {
            // SAFETY: any bytes are valid f32 bits; `align_to_mut` only yields aligned frames.
            let (head, frames, tail) = unsafe { data.align_to_mut::<[f32; 2]>() };
            if head.is_empty() && tail.is_empty() {
                // The engine's own format: the mixer writes the buffer directly.
                mixer.render(frames);
                return;
            }
        }
        mixer.begin(data.len() / self.block, self.rate);
        let width = self.sample.bytes();
        for frame in data.chunks_exact_mut(self.block) {
            let [l, r] = mixer.at_rate(self.rate);
            if self.channels == 1 {
                self.sample.put(frame, f32::midpoint(l, r));
                continue;
            }
            let (left, rest) = frame.split_at_mut(width);
            let (right, rest) = rest.split_at_mut(width);
            self.sample.put(left, l);
            self.sample.put(right, r);
            // Zero bits are silence in every supported sample format.
            rest.fill(0);
        }
    }
}

/// The device's shared-mode mix format.
fn mix_format(client: &Com<IAudioClientVtbl>) -> Option<WaveFormatExtensible> {
    let mut p = ptr::null_mut();
    // SAFETY: GetMixFormat writes a CoTaskMemAlloc'd WAVEFORMATEX (extensible when its tag and
    // cbSize say so), which is copied out unaligned and then freed exactly once.
    unsafe {
        if (client.vtbl().get_mix_format)(client.this(), &raw mut p) < 0 || p.is_null() {
            return None;
        }
        let head = p.read_unaligned();
        let format =
            if head.format_tag == WAVE_FORMAT_EXTENSIBLE && head.cb_size >= EXTENSIBLE_EXTRA {
                p.cast::<WaveFormatExtensible>().read_unaligned()
            } else {
                WaveFormatExtensible {
                    format: WaveFormatEx { cb_size: 0, ..head },
                    valid_bits_per_sample: head.bits_per_sample,
                    channel_mask: 0,
                    sub_format: Guid::new(0),
                }
            };
        CoTaskMemFree(p.cast());
        Some(format)
    }
}

// ---- Opening ----

/// An initialized stream, owned by the render thread.
struct Client {
    // Released before the audio client.
    render: Com<IAudioRenderClientVtbl>,
    audio: Com<IAudioClientVtbl>,
    layout: Layout,
    /// Frames in the device buffer.
    buffer: u32,
    exclusive: bool,
    /// `GetStreamLatency` in 100 ns units.
    latency: i64,
}

impl Client {
    /// Finishes an initialized `audio` client: event, buffer size, render service and latency.
    fn finish(
        audio: Com<IAudioClientVtbl>,
        event: Event,
        layout: Layout,
        exclusive: bool,
    ) -> Option<Self> {
        let v = audio.vtbl();
        let (mut buffer, mut latency) = (0, 0);
        // SAFETY: the client is initialized; the out pointers are valid for writes.
        unsafe {
            if (v.set_event_handle)(audio.this(), event.0) < 0
                || (v.get_buffer_size)(audio.this(), &raw mut buffer) < 0
                || buffer == 0
            {
                return None;
            }
            if (v.get_stream_latency)(audio.this(), &raw mut latency) < 0 {
                latency = UNKNOWN_LATENCY;
            }
        }
        // SAFETY: GetService writes an owned IAudioRenderClient on success.
        let render =
            unsafe { create(|out| (v.get_service)(audio.this(), &IID_IAUDIO_RENDER_CLIENT, out))? };
        Some(Self {
            render,
            audio,
            layout,
            buffer,
            exclusive,
            latency,
        })
    }
}

/// Exclusive mode exactly as CHUNITHM opens it: event-driven 48 kHz stereo with a 12.5 ms buffer
/// (periodicity equal to the duration), trying float then PCM 32, 24-in-32, 24 and 16 bits.
fn open_exclusive(device: &Com<IMMDeviceVtbl>, event: Event) -> Option<Client> {
    const FORMATS: [(u16, u16, bool); 5] = [
        (32, 32, true),
        (32, 32, false),
        (32, 24, false),
        (24, 24, false),
        (16, 16, false),
    ];
    for (bits, valid, float) in FORMATS {
        let format = WaveFormatExtensible::stereo(OUTPUT_RATE, bits, valid, float);
        let layout = Layout::of(&format)?;
        let mut duration = EXCLUSIVE_DURATION;
        // The second pass retries once with the aligned size the driver asked for.
        for _ in 0..2 {
            let audio = activate::<IAudioClientVtbl>(device)?;
            // SAFETY: `format` outlives the call; the session GUID may be null.
            let hr = unsafe {
                (audio.vtbl().initialize)(
                    audio.this(),
                    AUDCLNT_SHAREMODE_EXCLUSIVE,
                    AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                    duration,
                    duration,
                    format.as_ptr(),
                    ptr::null(),
                )
            };
            if hr == AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED {
                let mut frames = 0;
                // SAFETY: after this error GetBufferSize reports the next aligned size.
                if unsafe { (audio.vtbl().get_buffer_size)(audio.this(), &raw mut frames) } < 0
                    || frames == 0
                {
                    break;
                }
                // Microsoft's procedure: round frames / rate to the nearest 100 ns.
                duration = (HUNDRED_NANOSECONDS_PER_SECOND * f64::from(frames) / f64::from(OUTPUT_RATE) + 0.5) as i64;
                continue;
            }
            // No format helps while another client holds the device or policy forbids it.
            if hr == AUDCLNT_E_DEVICE_IN_USE || hr == AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED {
                return None;
            }
            if hr >= 0
                && let Some(client) = Client::finish(audio, event, layout, true)
            {
                return Some(client);
            }
            break;
        }
    }
    None
}

/// Shared mode: 48 kHz float stereo converted by the engine, else the mix format itself.
fn open_shared(device: &Com<IMMDeviceVtbl>, event: Event) -> Option<Client> {
    let desired = WaveFormatExtensible::stereo(OUTPUT_RATE, 32, 32, true);
    let convert = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
    shared_stream(device, event, &desired, convert).or_else(|| {
        let mix = mix_format(&activate(device)?)?;
        shared_stream(device, event, &mix, 0)
    })
}

/// A shared event-driven stream in `format`: at the engine's minimum period through
/// `IAudioClient3` when available, else at the default device period.
fn shared_stream(
    device: &Com<IMMDeviceVtbl>,
    event: Event,
    format: &WaveFormatExtensible,
    flags: u32,
) -> Option<Client> {
    let layout = Layout::of(format)?;
    let flags = flags | AUDCLNT_STREAMFLAGS_EVENTCALLBACK;
    if let Some(audio) = activate::<IAudioClient3Vtbl>(device) {
        let v = audio.vtbl();
        let (mut default, mut fundamental, mut min, mut max) = (0, 0, 0, 0);
        // SAFETY: `format` outlives both calls; the out pointers are valid for writes.
        let initialized = unsafe {
            (v.get_shared_mode_engine_period)(
                audio.this(),
                format.as_ptr(),
                &raw mut default,
                &raw mut fundamental,
                &raw mut min,
                &raw mut max,
            ) >= 0
                && min > 0
                && (v.initialize_shared_audio_stream)(
                    audio.this(),
                    flags,
                    min,
                    format.as_ptr(),
                    ptr::null(),
                ) >= 0
        };
        if initialized {
            // SAFETY: IAudioClient3 derives from IAudioClient.
            let audio = unsafe { audio.into_base() };
            if let Some(client) = Client::finish(audio, event, layout, false) {
                return Some(client);
            }
        }
    }
    let audio = activate::<IAudioClientVtbl>(device)?;
    // SAFETY: `format` outlives the call; zero duration and period pick the engine defaults.
    let hr = unsafe {
        (audio.vtbl().initialize)(
            audio.this(),
            AUDCLNT_SHAREMODE_SHARED,
            flags,
            0,
            0,
            format.as_ptr(),
            ptr::null(),
        )
    };
    if hr < 0 {
        return None;
    }
    Client::finish(audio, event, layout, false)
}

// ---- Render thread ----

/// An auto-reset Win32 event, signalled by the device each period and by [`Stream`]'s drop.
#[derive(Clone, Copy)]
struct Event(Handle);

// SAFETY: event handles are process-wide kernel objects usable from any thread.
unsafe impl Send for Event {}

/// State the render thread publishes and the control thread reads.
struct Shared {
    stop: AtomicBool,
    /// The stream's sample rate, or 0 when no stream is running.
    rate: AtomicU32,
    /// `GetStreamLatency` in 100 ns units, negative when unknown.
    latency: AtomicI64,
    /// Frames queued in the device buffer right after the last write.
    queued: AtomicU32,
}

/// Why the render loop stopped early.
struct DeviceLost;

/// Balances a successful `CoInitializeEx` on this thread.
struct ComScope;

impl Drop for ComScope {
    fn drop(&mut self) {
        // SAFETY: created only after CoInitializeEx succeeded on this thread.
        unsafe { CoUninitialize() };
    }
}

/// Registers the thread with MMCSS for the life of the value.
struct Mmcss(Handle);

impl Mmcss {
    fn pro_audio() -> Self {
        let mut index = 0;
        // SAFETY: the task name is NUL-terminated UTF-16; `index` is writable.
        Self(unsafe { AvSetMmThreadCharacteristicsW(PRO_AUDIO.as_ptr(), &raw mut index) })
    }
}

impl Drop for Mmcss {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the handle came from AvSetMmThreadCharacteristicsW on this thread.
            unsafe { AvRevertMmThreadCharacteristics(self.0) };
        }
    }
}

/// Counts a failed call and reports whether the device is gone.
fn check(mixer: &Mixer, hr: Hresult) -> Result<bool, DeviceLost> {
    if hr >= 0 {
        return Ok(true);
    }
    mixer.mailbox.statistics.errors.fetch_add(1, Ordering::Relaxed);
    if hr == AUDCLNT_E_DEVICE_INVALIDATED {
        Err(DeviceLost)
    } else {
        Ok(false)
    }
}

impl Client {
    /// Renders every free frame of the device buffer (the whole buffer in exclusive mode).
    fn period(&self, mixer: &mut Mixer, shared: &Shared) -> Result<(), DeviceLost> {
        let (audio, render) = (self.audio.vtbl(), self.render.vtbl());
        let frames = if self.exclusive {
            self.buffer
        } else {
            let mut padding = 0;
            // SAFETY: the client is initialized and `padding` is writable.
            let hr = unsafe { (audio.get_current_padding)(self.audio.this(), &raw mut padding) };
            if !check(mixer, hr)? {
                return Ok(());
            }
            self.buffer.saturating_sub(padding)
        };
        if frames == 0 {
            return Ok(());
        }
        let mut data = ptr::null_mut();
        // SAFETY: at most the free frames are requested; `data` is writable.
        let hr = unsafe { (render.get_buffer)(self.render.this(), frames, &raw mut data) };
        if !check(mixer, hr)? || data.is_null() {
            return Ok(());
        }
        // SAFETY: GetBuffer returned `frames` frames of `block` bytes each, writable until
        // ReleaseBuffer.
        let bytes =
            unsafe { std::slice::from_raw_parts_mut(data, frames as usize * self.layout.block) };
        self.layout.fill(mixer, bytes);
        // SAFETY: releases exactly the frames obtained above, all written.
        let hr = unsafe { (render.release_buffer)(self.render.this(), frames, 0) };
        check(mixer, hr)?;
        let queued = if self.exclusive { frames } else { self.buffer };
        shared.queued.store(queued, Ordering::Relaxed);
        Ok(())
    }

    /// Pre-fills, starts and renders until stopped or the device is lost.
    fn run(&self, mixer: &mut Mixer, shared: &Shared, event: Event) -> Result<(), DeviceLost> {
        loop {
            // SAFETY: the event handle stays open until this thread is joined.
            let wait = unsafe { WaitForSingleObject(event.0, WAIT_MS) };
            if shared.stop.load(Ordering::Acquire) {
                return Ok(());
            }
            match wait {
                WAIT_OBJECT_0 => self.period(mixer, shared)?,
                WAIT_FAILED => {
                    mixer.mailbox.statistics.errors.fetch_add(1, Ordering::Relaxed);
                    return Err(DeviceLost);
                }
                // A device that stops signalling stalls output; count it and keep waiting.
                _ => {
                    mixer.mailbox.statistics.errors.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
    }
}

/// The render thread: opens the stream, reports the backend name through `ready` (`None` on
/// failure), then renders until [`Shared::stop`] is set.
fn render_thread(
    mut mixer: Mixer,
    shared: &Shared,
    event: Event,
    exclusive: bool,
    ready: SyncSender<Option<&'static str>>,
) {
    // SAFETY: plain call on a fresh thread; balanced by `ComScope` on success.
    if unsafe { CoInitializeEx(ptr::null_mut(), COINIT_MULTITHREADED) } < 0 {
        let _ = ready.send(None);
        return;
    }
    let _com = ComScope;
    let client = default_device().and_then(|device| {
        exclusive
            .then(|| open_exclusive(&device, event))
            .flatten()
            .or_else(|| open_shared(&device, event))
    });
    let Some(client) = client else {
        let _ = ready.send(None);
        return;
    };
    let _mmcss = Mmcss::pro_audio();
    // Load the buffer before starting, as WASAPI requires for glitch-free exclusive start-up.
    // SAFETY: the client is initialized and not yet started.
    let started = client.period(&mut mixer, shared).is_ok()
        && unsafe { (client.audio.vtbl().start)(client.audio.this()) } >= 0;
    if !started {
        let _ = ready.send(None);
        return;
    }
    shared.latency.store(client.latency, Ordering::Relaxed);
    shared.rate.store(client.layout.rate, Ordering::Release);
    let name = if client.exclusive {
        "WASAPI exclusive"
    } else {
        "WASAPI shared"
    };
    let _ = ready.send(Some(name));
    drop(ready);
    // A lost device has already been counted in the stats.
    let _ = client.run(&mut mixer, shared, event);
    shared.rate.store(0, Ordering::Relaxed);
    // SAFETY: the client was started above.
    unsafe { (client.audio.vtbl().stop)(client.audio.this()) };
}

/// The running render thread and the event it waits on.
pub(super) struct Stream {
    shared: Arc<Shared>,
    event: Event,
    thread: Option<JoinHandle<()>>,
}

pub(super) fn open(mixer: Mixer) -> Option<(Stream, &'static str)> {
    let exclusive = std::env::var("LUMINA_AUDIO_EXCLUSIVE").is_ok_and(|v| v == "1");
    // SAFETY: an unnamed auto-reset event with default security; checked for null.
    let event = Event(unsafe { CreateEventW(ptr::null_mut(), 0, 0, ptr::null()) });
    if event.0.is_null() {
        return None;
    }
    let shared = Arc::new(Shared {
        stop: AtomicBool::new(false),
        rate: AtomicU32::new(0),
        latency: AtomicI64::new(UNKNOWN_LATENCY),
        queued: AtomicU32::new(0),
    });
    let (ready, opened) = sync_channel(1);
    let thread = {
        let shared = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("lumina-audio".into())
            .spawn(move || render_thread(mixer, &shared, event, exclusive, ready))
    };
    let mut stream = Stream {
        shared,
        event,
        thread: thread.ok(),
    };
    stream.thread.as_ref()?;
    if let Ok(Some(name)) = opened.recv() {
        return Some((stream, name));
    }
    if let Some(thread) = stream.thread.take() {
        let _ = thread.join();
    }
    eprintln!("Audio unavailable. Could not start a WASAPI stream.");
    None
}

/// `GetStreamLatency` and the frames queued after the last write, in milliseconds.
pub(super) fn delay(stream: &Stream) -> (Option<f64>, Option<f64>) {
    let shared = &stream.shared;
    let rate = shared.rate.load(Ordering::Acquire);
    if rate == 0 {
        return (None, None);
    }
    let latency = shared.latency.load(Ordering::Relaxed);
    #[expect(
        clippy::cast_precision_loss,
        reason = "stream latencies are far below 2^52"
    )]
    let latency = (latency >= 0).then(|| latency as f64 / HUNDRED_NANOSECONDS_PER_MILLISECOND);
    let queued = f64::from(shared.queued.load(Ordering::Relaxed)) * MILLISECONDS_PER_SECOND / f64::from(rate);
    (latency, Some(queued))
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        // SAFETY: the event is open until the CloseHandle below, after the thread is joined.
        unsafe { SetEvent(self.event.0) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // SAFETY: the render thread, the only other user, has exited; closed once.
        unsafe { CloseHandle(self.event.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::super::Mailbox;
    use super::*;

    #[test]
    fn guids_split_like_the_sdk() {
        let g = KSDATAFORMAT_SUBTYPE_PCM;
        assert_eq!((g.data1, g.data2, g.data3), (1, 0, 0x10));
        assert_eq!(g.data4, [0x80, 0, 0, 0xAA, 0, 0x38, 0x9B, 0x71]);
    }

    #[test]
    fn exclusive_formats_map_to_sample_layouts() {
        let layout = |bits, valid, float| {
            Layout::of(&WaveFormatExtensible::stereo(OUTPUT_RATE, bits, valid, float)).map(|l| l.sample)
        };
        assert_eq!(layout(32, 32, true), Some(Sample::F32));
        assert_eq!(layout(32, 32, false), Some(Sample::I32));
        assert_eq!(layout(32, 24, false), Some(Sample::I32));
        assert_eq!(layout(24, 24, false), Some(Sample::I24));
        assert_eq!(layout(16, 16, false), Some(Sample::I16));
        assert_eq!(layout(8, 8, false), None);
    }

    #[test]
    fn writes_stereo_to_the_front_pair_and_averages_mono() {
        let mut quad = WaveFormatExtensible::stereo(OUTPUT_RATE, 16, 16, false);
        quad.format.channels = 4;
        quad.format.block_align = 8;
        let (mailbox, mut mixer) = Mixer::new();
        let track = Mailbox::track(&mailbox).unwrap();
        track.install([[0.5, -0.25]; 2].into_iter());
        let mut data = [0xFF; 16];
        Layout::of(&quad).unwrap().fill(&mut mixer, &mut data);
        let samples: Vec<i16> = data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i16::from_le_bytes(*b))
            .collect();
        assert_eq!(samples, [16_383, -8_191, 0, 0, 16_383, -8_191, 0, 0]);

        // A plain (non-extensible) WAVE_FORMAT_IEEE_FLOAT mono mix format.
        let mut mono = WaveFormatExtensible::stereo(OUTPUT_RATE, 32, 32, true);
        mono.format.format_tag = WAVE_FORMAT_IEEE_FLOAT;
        mono.format.channels = 1;
        mono.format.block_align = 4;
        mono.format.cb_size = 0;
        track.install([[0.5, -0.25]].into_iter());
        let mut data = [0; 4];
        Layout::of(&mono).unwrap().fill(&mut mixer, &mut data);
        assert!((f32::from_le_bytes(data) - 0.125).abs() < 1e-6);
    }
}
