//! Native macOS output: the default output Audio Unit (AUHAL) of Core Audio.
//!
//! A render callback feeds the unit interleaved 48 kHz stereo `f32`; the AUHAL converts to the
//! device's own rate and channel layout. AudioToolbox and CoreAudio are system frameworks and are
//! linked directly. The ABI types below mirror `<CoreAudioTypes/CoreAudioBaseTypes.h>`,
//! `<AudioToolbox/AudioComponent.h>`, `<AudioToolbox/AUComponent.h>` and
//! `<CoreAudio/AudioHardwareBase.h>`; their sizes and offsets are asserted at compile time for
//! the LP64 Apple targets.
#![expect(clippy::struct_field_names, reason = "fields carry the C member names")]

use super::{Mixer, OUTPUT_RATE};
use std::ffi::c_void;
use std::mem::{MaybeUninit, offset_of};
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicU64, Ordering};

type OSStatus = i32;
type AudioObjectID = u32;
type Ptr = *mut c_void;

const NO_ERR: OSStatus = 0;

/// A four-character code (`'auou'`) as the big-endian `u32` Apple's headers spell it as.
const fn fourcc(code: [u8; 4]) -> u32 {
    u32::from_be_bytes(code)
}

// ---- AudioToolbox: components and units ----

/// `kAudioUnitType_Output`.
const AUDIO_UNIT_TYPE_OUTPUT: u32 = fourcc(*b"auou");
/// `kAudioUnitSubType_DefaultOutput`: the AUHAL bound to (and following) the default device.
const AUDIO_UNIT_SUB_TYPE_DEFAULT_OUTPUT: u32 = fourcc(*b"def ");
/// `kAudioUnitManufacturer_Apple`.
const AUDIO_UNIT_MANUFACTURER_APPLE: u32 = fourcc(*b"appl");
/// `kAudioUnitProperty_StreamFormat`.
const AUDIO_UNIT_PROPERTY_STREAM_FORMAT: u32 = 8;
/// `kAudioUnitProperty_Latency` (`Float64` seconds, global scope).
const AUDIO_UNIT_PROPERTY_LATENCY: u32 = 12;
/// `kAudioUnitProperty_SetRenderCallback`.
const AUDIO_UNIT_PROPERTY_SET_RENDER_CALLBACK: u32 = 23;
/// `kAudioUnitScope_Global`.
const AUDIO_UNIT_SCOPE_GLOBAL: u32 = 0;
/// `kAudioUnitScope_Input`.
const AUDIO_UNIT_SCOPE_INPUT: u32 = 1;
/// `kAudioUnitRenderAction_OutputIsSilence`.
const RENDER_ACTION_OUTPUT_IS_SILENCE: u32 = 1 << 4;

/// `kAudioFormatLinearPCM`.
const AUDIO_FORMAT_LINEAR_PCM: u32 = fourcc(*b"lpcm");
/// `kAudioFormatFlagIsFloat`.
const AUDIO_FORMAT_FLAG_IS_FLOAT: u32 = 1 << 0;
/// `kAudioFormatFlagIsPacked`. Native endian is the absence of `kAudioFormatFlagIsBigEndian`.
const AUDIO_FORMAT_FLAG_IS_PACKED: u32 = 1 << 3;

// ---- CoreAudio: the HAL ----

/// `kAudioObjectSystemObject`.
const AUDIO_OBJECT_SYSTEM_OBJECT: AudioObjectID = 1;
/// `kAudioObjectUnknown`.
const AUDIO_OBJECT_UNKNOWN: AudioObjectID = 0;
/// `kAudioObjectPropertyScopeGlobal`.
const SCOPE_GLOBAL: u32 = fourcc(*b"glob");
/// `kAudioObjectPropertyScopeOutput`.
const SCOPE_OUTPUT: u32 = fourcc(*b"outp");
/// `kAudioObjectPropertyElementMain` (formerly `...ElementMaster`).
const ELEMENT_MAIN: u32 = 0;
/// `kAudioHardwarePropertyDefaultOutputDevice`.
const HARDWARE_DEFAULT_OUTPUT_DEVICE: u32 = fourcc(*b"dOut");
/// `kAudioDevicePropertyNominalSampleRate` (`Float64`).
const DEVICE_NOMINAL_SAMPLE_RATE: u32 = fourcc(*b"nsrt");
/// `kAudioDevicePropertyBufferFrameSize` (`UInt32` device frames, per process).
const DEVICE_BUFFER_FRAME_SIZE: u32 = fourcc(*b"fsiz");
/// `kAudioDevicePropertyBufferFrameSizeRange` (`AudioValueRange`).
const DEVICE_BUFFER_FRAME_SIZE_RANGE: u32 = fourcc(*b"fsz#");
/// `kAudioDevicePropertyLatency` (`UInt32` frames).
const DEVICE_LATENCY: u32 = fourcc(*b"ltnc");
/// `kAudioDevicePropertySafetyOffset` (`UInt32` frames).
const DEVICE_SAFETY_OFFSET: u32 = fourcc(*b"saft");
/// `kAudioDevicePropertyStreams` (`AudioStreamID` array).
const DEVICE_STREAMS: u32 = fourcc(*b"stm#");
/// `kAudioDeviceProcessorOverload`: notified when an I/O cycle missed its deadline.
const DEVICE_PROCESSOR_OVERLOAD: u32 = fourcc(*b"over");
/// `kAudioStreamPropertyLatency` (`UInt32` frames; same code as the device property).
const STREAM_LATENCY: u32 = fourcc(*b"ltnc");

/// The I/O period CHUNITHM uses: 600 frames of its 48 kHz WASAPI exclusive stream.
const BUFFER_SECONDS: f64 = 0.0125;

/// Output stream IDs read from a device; only the first one is used.
const MAXIMUM_OUTPUT_STREAMS: usize = 16;
const MILLISECONDS_PER_SECOND: f64 = 1000.;

/// `AudioComponentDescription`.
#[repr(C)]
struct AudioComponentDescription {
    component_type: u32,
    component_sub_type: u32,
    component_manufacturer: u32,
    component_flags: u32,
    component_flags_mask: u32,
}

/// `AudioStreamBasicDescription`.
#[repr(C)]
struct AudioStreamBasicDescription {
    sample_rate: f64,
    format_id: u32,
    format_flags: u32,
    bytes_per_packet: u32,
    frames_per_packet: u32,
    bytes_per_frame: u32,
    channels_per_frame: u32,
    bits_per_channel: u32,
    reserved: u32,
}

/// `AURenderCallback`.
type RenderCallback = unsafe extern "C" fn(
    ref_con: Ptr,
    action_flags: *mut u32,
    time_stamp: *const c_void,
    bus_number: u32,
    number_frames: u32,
    data: *mut AudioBufferList,
) -> OSStatus;

/// `AURenderCallbackStruct`.
#[repr(C)]
struct RenderCallbackStruct {
    input_proc: Option<RenderCallback>,
    input_proc_ref_con: Ptr,
}

/// `AudioBuffer`.
#[repr(C)]
struct AudioBuffer {
    number_channels: u32,
    data_byte_size: u32,
    data: Ptr,
}

/// `AudioBufferList`: `number_buffers` buffers follow in place of the one declared.
#[repr(C)]
struct AudioBufferList {
    number_buffers: u32,
    buffers: [AudioBuffer; 1],
}

/// `AudioObjectPropertyAddress`.
#[repr(C)]
struct AudioObjectPropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

/// `AudioValueRange`.
#[repr(C)]
#[derive(Clone, Copy)]
struct AudioValueRange {
    minimum: f64,
    maximum: f64,
}

/// `AudioObjectPropertyListenerProc`.
type ListenerProc = unsafe extern "C" fn(
    object: AudioObjectID,
    number_addresses: u32,
    addresses: *const AudioObjectPropertyAddress,
    client_data: Ptr,
) -> OSStatus;

const _: () = {
    assert!(size_of::<AudioComponentDescription>() == 20);
    assert!(
        size_of::<AudioStreamBasicDescription>() == 40
            && offset_of!(AudioStreamBasicDescription, format_id) == 8
            && offset_of!(AudioStreamBasicDescription, channels_per_frame) == 28
    );
    assert!(
        size_of::<RenderCallbackStruct>() == 16
            && offset_of!(RenderCallbackStruct, input_proc_ref_con) == 8
    );
    assert!(size_of::<AudioBuffer>() == 16 && offset_of!(AudioBuffer, data) == 8);
    assert!(size_of::<AudioBufferList>() == 24 && offset_of!(AudioBufferList, buffers) == 8);
    assert!(size_of::<AudioObjectPropertyAddress>() == 12);
    assert!(size_of::<AudioValueRange>() == 16);
};

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioComponentFindNext(component: Ptr, description: *const AudioComponentDescription)
    -> Ptr;
    fn AudioComponentInstanceNew(component: Ptr, instance: *mut Ptr) -> OSStatus;
    fn AudioComponentInstanceDispose(instance: Ptr) -> OSStatus;
    fn AudioUnitSetProperty(
        unit: Ptr,
        id: u32,
        scope: u32,
        element: u32,
        data: *const c_void,
        size: u32,
    ) -> OSStatus;
    fn AudioUnitGetProperty(
        unit: Ptr,
        id: u32,
        scope: u32,
        element: u32,
        data: *mut c_void,
        size: *mut u32,
    ) -> OSStatus;
    fn AudioUnitInitialize(unit: Ptr) -> OSStatus;
    fn AudioUnitUninitialize(unit: Ptr) -> OSStatus;
    fn AudioOutputUnitStart(unit: Ptr) -> OSStatus;
    fn AudioOutputUnitStop(unit: Ptr) -> OSStatus;
}

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectGetPropertyData(
        object: AudioObjectID,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: *mut u32,
        data: *mut c_void,
    ) -> OSStatus;
    fn AudioObjectSetPropertyData(
        object: AudioObjectID,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        size: u32,
        data: *const c_void,
    ) -> OSStatus;
    fn AudioObjectAddPropertyListener(
        object: AudioObjectID,
        address: *const AudioObjectPropertyAddress,
        listener: ListenerProc,
        client_data: Ptr,
    ) -> OSStatus;
    fn AudioObjectRemovePropertyListener(
        object: AudioObjectID,
        address: *const AudioObjectPropertyAddress,
        listener: ListenerProc,
        client_data: Ptr,
    ) -> OSStatus;
}

/// What the unit is fed: interleaved native-endian stereo `f32` at the mixer rate.
const FORMAT: AudioStreamBasicDescription = AudioStreamBasicDescription {
    sample_rate: OUTPUT_RATE as f64,
    format_id: AUDIO_FORMAT_LINEAR_PCM,
    format_flags: AUDIO_FORMAT_FLAG_IS_FLOAT | AUDIO_FORMAT_FLAG_IS_PACKED,
    bytes_per_packet: size_of::<[f32; 2]>() as u32,
    frames_per_packet: 1,
    bytes_per_frame: size_of::<[f32; 2]>() as u32,
    channels_per_frame: 2,
    bits_per_channel: 32,
    reserved: 0,
};

static OVERLOAD_ADDRESS: AudioObjectPropertyAddress = AudioObjectPropertyAddress {
    selector: DEVICE_PROCESSOR_OVERLOAD,
    scope: SCOPE_GLOBAL,
    element: ELEMENT_MAIN,
};

/// Processor overloads reported by the HAL, process-wide. The listener touches only this static,
/// so a notification racing with listener removal can never reach freed memory; each stream adds
/// the growth it observes to its own error count from the render thread.
static OVERLOADS: AtomicU64 = AtomicU64::new(0);

/// Reads a fixed-size HAL property.
///
/// # Safety
/// `T` must be the property's C type, valid for any bit pattern the HAL writes.
unsafe fn get<T: Copy>(object: AudioObjectID, selector: u32, scope: u32) -> Option<T> {
    let address = AudioObjectPropertyAddress {
        selector,
        scope,
        element: ELEMENT_MAIN,
    };
    let mut value = MaybeUninit::<T>::zeroed();
    let mut size = size_of::<T>() as u32;
    // SAFETY: `value` is writable for `size` bytes and the address outlives the call.
    let status = unsafe {
        AudioObjectGetPropertyData(
            object,
            &raw const address,
            0,
            ptr::null(),
            &raw mut size,
            value.as_mut_ptr().cast(),
        )
    };
    // SAFETY: the HAL wrote a whole `T` (zeroed memory is a valid `T` by the caller's contract).
    (status == NO_ERR && size as usize == size_of::<T>()).then(|| unsafe { value.assume_init() })
}

/// Writes a fixed-size HAL property.
///
/// # Safety
/// `T` must be the property's C type.
unsafe fn set<T>(object: AudioObjectID, selector: u32, scope: u32, value: &T) -> bool {
    let address = AudioObjectPropertyAddress {
        selector,
        scope,
        element: ELEMENT_MAIN,
    };
    // SAFETY: `value` is readable for `size_of::<T>()` bytes and the address outlives the call.
    unsafe {
        AudioObjectSetPropertyData(
            object,
            &raw const address,
            0,
            ptr::null(),
            size_of::<T>() as u32,
            ptr::from_ref(value).cast(),
        ) == NO_ERR
    }
}

/// Sets a property of an Audio Unit on element 0.
///
/// # Safety
/// `unit` must be a live instance and `T` the property's C type.
unsafe fn set_unit<T>(unit: Ptr, id: u32, scope: u32, value: &T) -> Option<()> {
    // SAFETY: `value` is readable for `size_of::<T>()` bytes; the unit copies it.
    let status = unsafe {
        AudioUnitSetProperty(
            unit,
            id,
            scope,
            0,
            ptr::from_ref(value).cast(),
            size_of::<T>() as u32,
        )
    };
    (status == NO_ERR).then_some(())
}

/// Owned by the render thread while the unit runs, and by the stream before and after.
struct Render {
    mixer: Mixer,
    /// The value of [`OVERLOADS`] already counted as stream errors.
    overloads: u64,
}

pub(super) struct Stream {
    /// The `AudioComponentInstance`, null until created.
    unit: Ptr,
    initialized: bool,
    running: bool,
    /// The device the overload listener is registered on.
    listening: Option<AudioObjectID>,
    render: NonNull<Render>,
    /// Device latency, safety offset, stream latency, I/O buffer and unit latency, read at open.
    latency_ms: Option<f64>,
}

// SAFETY: the render state's heap address is stable and only the unit's I/O thread touches it
// while the unit exists; the control thread only reads plain fields and calls Core Audio API,
// which is thread-safe.
unsafe impl Send for Stream {}

pub(super) fn open(mixer: Mixer) -> Option<(Stream, &'static str)> {
    let render = NonNull::from(Box::leak(Box::new(Render {
        mixer,
        overloads: OVERLOADS.load(Ordering::Relaxed),
    })));
    let mut stream = Stream {
        unit: ptr::null_mut(),
        initialized: false,
        running: false,
        listening: None,
        render,
        latency_ms: None,
    };
    // SAFETY: the stream owns the render state until it is dropped, which tears the unit down
    // first; a failed start is undone by that same drop.
    if unsafe { start(&mut stream) }.is_some() {
        Some((stream, "Core Audio"))
    } else {
        drop(stream);
        eprintln!("Audio unavailable. Could not start the Core Audio default output.");
        None
    }
}

/// Creates, configures and starts the default output unit, recording each step in `stream`.
///
/// # Safety
/// `stream.render` must be live and owned by `stream`.
unsafe fn start(stream: &mut Stream) -> Option<()> {
    let description = AudioComponentDescription {
        component_type: AUDIO_UNIT_TYPE_OUTPUT,
        component_sub_type: AUDIO_UNIT_SUB_TYPE_DEFAULT_OUTPUT,
        component_manufacturer: AUDIO_UNIT_MANUFACTURER_APPLE,
        component_flags: 0,
        component_flags_mask: 0,
    };
    // SAFETY: plain Core Audio calls on live objects with valid pointers; results are checked
    // and every acquired resource is recorded in `stream` for its drop to release.
    unsafe {
        let component = AudioComponentFindNext(ptr::null_mut(), &raw const description);
        if component.is_null()
            || AudioComponentInstanceNew(component, &raw mut stream.unit) != NO_ERR
            || stream.unit.is_null()
        {
            return None;
        }
        let unit = stream.unit;
        set_unit(
            unit,
            AUDIO_UNIT_PROPERTY_STREAM_FORMAT,
            AUDIO_UNIT_SCOPE_INPUT,
            &FORMAT,
        )?;
        let callback = RenderCallbackStruct {
            input_proc: Some(render),
            input_proc_ref_con: stream.render.as_ptr().cast(),
        };
        set_unit(
            unit,
            AUDIO_UNIT_PROPERTY_SET_RENDER_CALLBACK,
            AUDIO_UNIT_SCOPE_INPUT,
            &callback,
        )?;
        let device = get::<AudioObjectID>(
            AUDIO_OBJECT_SYSTEM_OBJECT,
            HARDWARE_DEFAULT_OUTPUT_DEVICE,
            SCOPE_GLOBAL,
        )
        .filter(|&d| d != AUDIO_OBJECT_UNKNOWN);
        if let Some(device) = device {
            request_buffer(device);
            // The client data is only a token telling this stream's registration apart.
            if AudioObjectAddPropertyListener(
                device,
                &raw const OVERLOAD_ADDRESS,
                overload,
                stream.render.as_ptr().cast(),
            ) == NO_ERR
            {
                stream.listening = Some(device);
            }
        }
        if AudioUnitInitialize(unit) != NO_ERR {
            return None;
        }
        stream.initialized = true;
        if AudioOutputUnitStart(unit) != NO_ERR {
            return None;
        }
        stream.running = true;
        stream.latency_ms = device.and_then(|device| latency(unit, device));
    }
    Some(())
}

/// Asks for an I/O buffer of [`BUFFER_SECONDS`] at the device rate, clamped to what the device
/// allows. The size is a per-process setting, so other clients of the device are unaffected; a
/// refusal leaves the device's current size, which is harmless.
///
/// # Safety
/// `device` must be a HAL device ID.
unsafe fn request_buffer(device: AudioObjectID) {
    // SAFETY: the property types are `Float64` and `AudioValueRange`.
    let (rate, range) = unsafe {
        (
            get::<f64>(device, DEVICE_NOMINAL_SAMPLE_RATE, SCOPE_GLOBAL),
            get::<AudioValueRange>(device, DEVICE_BUFFER_FRAME_SIZE_RANGE, SCOPE_GLOBAL),
        )
    };
    let rate = rate
        .filter(|r| r.is_finite() && *r > 0.)
        .unwrap_or(f64::from(OUTPUT_RATE));
    let mut frames = (rate * BUFFER_SECONDS).round();
    if let Some(range) = range
        && range.minimum.is_finite()
        && range.maximum.is_finite()
        && range.minimum >= 1.
        && range.minimum <= range.maximum
    {
        frames = frames.clamp(
            range.minimum.ceil(),
            range.maximum.floor().max(range.minimum.ceil()),
        );
    }
    let frames = frames as u32;
    // SAFETY: the property type is `UInt32`.
    unsafe { set(device, DEVICE_BUFFER_FRAME_SIZE, SCOPE_GLOBAL, &frames) };
}

/// Output latency in milliseconds: everything between the render callback's buffer and the
/// device's converters, per Apple's HAL accounting, plus the unit's own processing latency.
///
/// # Safety
/// `unit` must be a live, initialized unit and `device` a HAL device ID.
unsafe fn latency(unit: Ptr, device: AudioObjectID) -> Option<f64> {
    // SAFETY: each property's type is `Float64`, `UInt32` or an `AudioStreamID` array as read.
    unsafe {
        let rate = get::<f64>(device, DEVICE_NOMINAL_SAMPLE_RATE, SCOPE_GLOBAL)
            .filter(|r| r.is_finite() && *r > 0.)?;
        let frames = |selector, scope| get::<u32>(device, selector, scope).map_or(0., f64::from);
        let mut device_frames = frames(DEVICE_LATENCY, SCOPE_OUTPUT)
            + frames(DEVICE_SAFETY_OFFSET, SCOPE_OUTPUT)
            + frames(DEVICE_BUFFER_FRAME_SIZE, SCOPE_GLOBAL);
        // The first output stream carries the first two channels the AUHAL writes.
        let address = AudioObjectPropertyAddress {
            selector: DEVICE_STREAMS,
            scope: SCOPE_OUTPUT,
            element: ELEMENT_MAIN,
        };
        let mut streams = [AUDIO_OBJECT_UNKNOWN; MAXIMUM_OUTPUT_STREAMS];
        let mut size = size_of_val(&streams) as u32;
        if AudioObjectGetPropertyData(
            device,
            &raw const address,
            0,
            ptr::null(),
            &raw mut size,
            streams.as_mut_ptr().cast(),
        ) == NO_ERR
            && size as usize >= size_of::<AudioObjectID>()
            && streams[0] != AUDIO_OBJECT_UNKNOWN
        {
            device_frames +=
                get::<u32>(streams[0], STREAM_LATENCY, SCOPE_GLOBAL).map_or(0., f64::from);
        }
        let mut seconds = 0f64;
        let mut size = size_of::<f64>() as u32;
        if AudioUnitGetProperty(
            unit,
            AUDIO_UNIT_PROPERTY_LATENCY,
            AUDIO_UNIT_SCOPE_GLOBAL,
            0,
            (&raw mut seconds).cast(),
            &raw mut size,
        ) != NO_ERR
            || !seconds.is_finite()
            || seconds < 0.
        {
            seconds = 0.;
        }
        Some((device_frames / rate + seconds) * MILLISECONDS_PER_SECOND)
    }
}

/// Counts a missed I/O deadline. Runs on a HAL notification thread.
unsafe extern "C" fn overload(
    _object: AudioObjectID,
    _number_addresses: u32,
    _addresses: *const AudioObjectPropertyAddress,
    _client_data: Ptr,
) -> OSStatus {
    OVERLOADS.fetch_add(1, Ordering::Relaxed);
    NO_ERR
}

/// The unit's render callback, once per I/O cycle on its real-time thread.
unsafe extern "C" fn render(
    ref_con: Ptr,
    action_flags: *mut u32,
    _time_stamp: *const c_void,
    _bus_number: u32,
    number_frames: u32,
    data: *mut AudioBufferList,
) -> OSStatus {
    // SAFETY: `ref_con` is the live render state, which only this callback touches while the unit
    // exists, and the unit never runs two render cycles at once. `data` is null or the unit's
    // buffer list of `number_buffers` buffers.
    unsafe {
        let state = &mut *ref_con.cast::<Render>();
        let overloads = OVERLOADS.load(Ordering::Relaxed);
        let mut errors = overloads.wrapping_sub(state.overloads);
        state.overloads = overloads;
        let buffers = match data.as_mut() {
            Some(list) => std::slice::from_raw_parts_mut(
                (&raw mut (*data).buffers).cast::<AudioBuffer>(),
                list.number_buffers as usize,
            ),
            None => &mut [],
        };
        if !fill(&mut state.mixer, buffers, number_frames as usize) {
            errors += 1;
            if let Some(flags) = action_flags.as_mut() {
                *flags |= RENDER_ACTION_OUTPUT_IS_SILENCE;
            }
        }
        if errors != 0 {
            state
                .mixer
                .mailbox
                .statistics
                .errors
                .fetch_add(errors, Ordering::Relaxed);
        }
    }
    NO_ERR
}

/// Mixes `frames` frames into `buffers`, interleaved or not, or silences them and returns
/// false when they cannot hold that many frames.
///
/// # Safety
/// Each buffer's `data` must be null or writable for its `data_byte_size` bytes.
unsafe fn fill(mixer: &mut Mixer, buffers: &mut [AudioBuffer], frames: usize) -> bool {
    let fits = |b: &AudioBuffer| {
        !b.data.is_null()
            && b.number_channels > 0
            && (b.data_byte_size as usize) >= frames * b.number_channels as usize * size_of::<f32>()
    };
    if buffers.is_empty() || !buffers.iter().all(fits) {
        for b in buffers.iter().filter(|b| !b.data.is_null()) {
            // SAFETY: the caller guarantees the buffer is writable for its byte size.
            unsafe { ptr::write_bytes(b.data.cast::<u8>(), 0, b.data_byte_size as usize) };
        }
        return false;
    }
    if let [b] = buffers
        && b.number_channels == 2
    {
        // The format set at open: one interleaved stereo buffer, checked to hold `frames`.
        // SAFETY: `fits` bounded the frames by the buffer's size; `f32` data is 4-aligned.
        let out = unsafe { std::slice::from_raw_parts_mut(b.data.cast::<[f32; 2]>(), frames) };
        mixer.render(out);
        return true;
    }
    // Any other layout: each buffer holds its own run of channels, interleaved within it. The
    // stereo pair goes to the first two channels, a lone channel gets the mono sum.
    let total: usize = buffers.iter().map(|b| b.number_channels as usize).sum();
    mixer.begin(frames, OUTPUT_RATE);
    for i in 0..frames {
        let [l, r] = mixer.mix();
        let mut first = 0;
        for b in &*buffers {
            let channels = b.number_channels as usize;
            // SAFETY: `fits` checked that `frames * channels` samples fit in the buffer.
            let out = unsafe {
                std::slice::from_raw_parts_mut(b.data.cast::<f32>().add(i * channels), channels)
            };
            for (k, sample) in out.iter_mut().enumerate() {
                *sample = match (total, first + k) {
                    (1, _) => f32::midpoint(l, r),
                    (_, 0) => l,
                    (_, 1) => r,
                    _ => 0.,
                };
            }
            first += channels;
        }
    }
    true
}

/// Device output latency (see [`latency`]); Core Audio exposes no queue beyond it.
pub(super) fn delay(stream: &Stream) -> (Option<f64>, Option<f64>) {
    (stream.latency_ms, None)
}

impl Drop for Stream {
    fn drop(&mut self) {
        // SAFETY: stopping, uninitializing and disposing the unit ends its I/O thread before the
        // render state the callback points at is freed; each step runs only if the matching
        // acquisition succeeded.
        unsafe {
            if let Some(device) = self.listening {
                AudioObjectRemovePropertyListener(
                    device,
                    &raw const OVERLOAD_ADDRESS,
                    overload,
                    self.render.as_ptr().cast(),
                );
            }
            if !self.unit.is_null() {
                if self.running {
                    AudioOutputUnitStop(self.unit);
                }
                if self.initialized {
                    AudioUnitUninitialize(self.unit);
                }
                AudioComponentInstanceDispose(self.unit);
            }
            drop(Box::from_raw(self.render.as_ptr()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::Mailbox;

    #[test]
    fn four_char_codes_match_the_headers() {
        assert_eq!(AUDIO_UNIT_TYPE_OUTPUT, 0x6175_6F75);
        assert_eq!(AUDIO_UNIT_SUB_TYPE_DEFAULT_OUTPUT, 0x6465_6620);
        assert_eq!(AUDIO_UNIT_MANUFACTURER_APPLE, 0x6170_706C);
        assert_eq!(AUDIO_FORMAT_LINEAR_PCM, 0x6C70_636D);
        assert_eq!(SCOPE_GLOBAL, 0x676C_6F62);
        assert_eq!(SCOPE_OUTPUT, 0x6F75_7470);
        assert_eq!(HARDWARE_DEFAULT_OUTPUT_DEVICE, 0x644F_7574);
        assert_eq!(DEVICE_BUFFER_FRAME_SIZE, 0x6673_697A);
        assert_eq!(DEVICE_BUFFER_FRAME_SIZE_RANGE, 0x6673_7A23);
        assert_eq!(DEVICE_LATENCY, 0x6C74_6E63);
        assert_eq!(DEVICE_SAFETY_OFFSET, 0x7361_6674);
        assert_eq!(DEVICE_PROCESSOR_OVERLOAD, 0x6F76_6572);
    }

    #[test]
    fn structs_have_the_header_layouts() {
        assert_eq!(size_of::<AudioStreamBasicDescription>(), 40);
        assert_eq!(size_of::<AudioComponentDescription>(), 20);
        assert_eq!(size_of::<RenderCallbackStruct>(), 16);
        assert_eq!(size_of::<AudioBuffer>(), 16);
        assert_eq!(size_of::<AudioBufferList>(), 24);
        assert_eq!(size_of::<AudioObjectPropertyAddress>(), 12);
        assert_eq!(size_of::<AudioValueRange>(), 16);
    }

    #[test]
    fn format_is_packed_interleaved_stereo_f32_at_48k() {
        assert_eq!(FORMAT.sample_rate.to_bits(), 48_000f64.to_bits());
        assert_eq!(
            (
                FORMAT.bytes_per_packet,
                FORMAT.bytes_per_frame,
                FORMAT.channels_per_frame,
                FORMAT.bits_per_channel
            ),
            (8, 8, 2, 32)
        );
        assert_eq!(FORMAT.format_flags, 0b1001);
    }

    fn buffer(samples: &mut [f32], channels: u32) -> AudioBuffer {
        AudioBuffer {
            number_channels: channels,
            data_byte_size: size_of_val(samples) as u32,
            data: samples.as_mut_ptr().cast(),
        }
    }

    #[test]
    fn fills_interleaved_and_planar_buffers_and_silences_short_ones() {
        let (mailbox, mut mixer) = Mixer::new();
        let track = Mailbox::track(&mailbox).unwrap();
        track.install([[0.25, -0.5]; 8].into_iter());
        let mut interleaved = [9f32; 4];
        let (mut l, mut r) = ([9f32; 2], [9f32; 2]);
        let mut short = [9f32; 3];
        // SAFETY: every buffer points at a live local array of its stated size.
        unsafe {
            assert!(fill(&mut mixer, &mut [buffer(&mut interleaved, 2)], 2));
            assert!(fill(
                &mut mixer,
                &mut [buffer(&mut l, 1), buffer(&mut r, 1)],
                2
            ));
            assert!(!fill(&mut mixer, &mut [buffer(&mut short, 2)], 2));
            assert!(!fill(&mut mixer, &mut [], 2));
        }
        assert_eq!(interleaved, [0.25, -0.5, 0.25, -0.5]);
        assert_eq!((l, r), ([0.25; 2], [-0.5; 2]));
        assert_eq!(short, [0.; 3]);
    }
}
