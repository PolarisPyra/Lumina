//! Native Linux output: a PipeWire stream, or a JACK client when PipeWire is absent.
//!
//! Both client libraries are loaded at run time with `dlopen`, so neither is an ELF dependency
//! and the binary starts on PipeWire-only, JACK-only or silent systems. The ABI types below
//! mirror `<pipewire/stream.h>`, `<spa/buffer/buffer.h>` and `<jack/jack.h>`. Their sizes and
//! offsets are asserted at compile time against values measured from the PipeWire 1.6 headers.
#![expect(
    clippy::cast_precision_loss,
    reason = "frame counts in timing reports are far below 2^52"
)]
#![expect(clippy::struct_field_names, reason = "fields carry the C symbol names")]

use super::{Mixer, OUTPUT_RATE};
use std::cell::UnsafeCell;
use std::ffi::{CString, c_char, c_int, c_void};
use std::mem::offset_of;
use std::ptr::{self, NonNull};
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[link(name = "dl")]
unsafe extern "C" {
    fn dlopen(file: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

const MILLISECONDS_PER_SECOND: f64 = 1000.0;
const RTLD_NOW: c_int = 2;

/// A `dlopen` handle, closed on drop.
struct Library(NonNull<c_void>);

impl Library {
    fn open(name: &str) -> Option<Self> {
        let name = CString::new(name).ok()?;
        // SAFETY: `name` is NUL-terminated and outlives the call.
        NonNull::new(unsafe { dlopen(name.as_ptr(), RTLD_NOW) }).map(Self)
    }

    /// Resolves `name` as a function pointer of type `T`.
    ///
    /// # Safety
    /// `T` must be an `extern "C"` function pointer type matching the symbol's C prototype.
    unsafe fn get<T: Copy>(&self, name: &str) -> Option<T> {
        debug_assert_eq!(size_of::<T>(), size_of::<*mut c_void>());
        let name = CString::new(name).ok()?;
        // SAFETY: the handle is open and `name` is NUL-terminated.
        let p = unsafe { dlsym(self.0.as_ptr(), name.as_ptr()) };
        // SAFETY: the caller guarantees `T` is the matching function pointer type.
        (!p.is_null()).then(|| unsafe { std::mem::transmute_copy::<*mut c_void, T>(&p) })
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: the handle came from dlopen and is closed once.
        unsafe { dlclose(self.0.as_ptr()) };
    }
}

macro_rules! api {
    ($name:ident { $($f:ident: fn($($a:ty),*) $(-> $r:ty)?;)* }) => {
        struct $name {
            $($f: unsafe extern "C" fn($($a),*) $(-> $r)?,)*
        }
        impl $name {
            fn load(lib: &Library) -> Option<Self> {
                // SAFETY: each field's type is the prototype from the library's public header.
                unsafe { Some(Self { $($f: lib.get(stringify!($f))?,)* }) }
            }
        }
    };
}

// ---- PipeWire ----

type Pointer = *mut c_void;

api!(PipeWire {
    pw_init: fn(*mut c_int, *mut *mut *mut c_char);
    pw_thread_loop_new: fn(*const c_char, Pointer) -> Pointer;
    pw_thread_loop_get_loop: fn(Pointer) -> Pointer;
    pw_thread_loop_start: fn(Pointer) -> c_int;
    pw_thread_loop_stop: fn(Pointer);
    pw_thread_loop_destroy: fn(Pointer);
    pw_stream_new_simple: fn(Pointer, *const c_char, Pointer, *const StreamEvents, Pointer) -> Pointer;
    pw_stream_connect: fn(Pointer, c_int, u32, c_int, *const *const u32, u32) -> c_int;
    pw_stream_destroy: fn(Pointer);
    pw_stream_dequeue_buffer: fn(Pointer) -> *mut PwBuffer;
    pw_stream_queue_buffer: fn(Pointer, *mut PwBuffer) -> c_int;
    pw_stream_get_time_n: fn(Pointer, *mut PwTime, usize) -> c_int;
});

type PropertiesNew = unsafe extern "C" fn(*const c_char, ...) -> Pointer;
type Callback = Option<unsafe extern "C" fn()>;

/// `struct pw_stream_events` (version 2).
#[repr(C)]
struct StreamEvents {
    version: u32,
    destroy: Callback,
    state_changed: Option<unsafe extern "C" fn(Pointer, c_int, c_int, *const c_char)>,
    control_info: Callback,
    io_changed: Callback,
    parameter_changed: Callback,
    add_buffer: Callback,
    remove_buffer: Callback,
    process: Option<unsafe extern "C" fn(Pointer)>,
    drained: Callback,
    command: Callback,
    trigger_done: Callback,
}

/// `struct pw_buffer` (leading fields).
#[repr(C)]
struct PwBuffer {
    buffer: *mut SpaBuffer,
    user_data: Pointer,
    size: u64,
    requested: u64,
}

/// `struct spa_buffer`.
#[repr(C)]
struct SpaBuffer {
    n_metadata: u32,
    n_datas: u32,
    metadata: Pointer,
    datas: *mut SpaData,
}

/// `struct spa_data`.
#[repr(C)]
struct SpaData {
    kind: u32,
    flags: u32,
    fd: i64,
    mapoffset: u32,
    maxsize: u32,
    data: Pointer,
    chunk: *mut SpaChunk,
}

/// `struct spa_chunk`.
#[repr(C)]
struct SpaChunk {
    offset: u32,
    size: u32,
    stride: i32,
    flags: i32,
}

/// `struct pw_time` as of PipeWire 1.0 (`get_time_n` copies at most `size_of` bytes).
#[repr(C)]
#[derive(Default)]
struct PwTime {
    now: i64,
    rate_numerator: u32,
    rate_denominator: u32,
    ticks: u64,
    delay: i64,
    queued: u64,
    buffered: u64,
    queued_buffers: u32,
    available_buffers: u32,
    size: u64,
}

const _: () = {
    assert!(size_of::<StreamEvents>() == 96);
    assert!(
        offset_of!(StreamEvents, state_changed) == 16 && offset_of!(StreamEvents, process) == 64
    );
    assert!(size_of::<PwBuffer>() <= 40 && offset_of!(PwBuffer, requested) == 24);
    assert!(size_of::<SpaBuffer>() == 24 && offset_of!(SpaBuffer, datas) == 16);
    assert!(
        size_of::<SpaData>() == 40
            && offset_of!(SpaData, maxsize) == 20
            && offset_of!(SpaData, chunk) == 32
    );
    assert!(size_of::<SpaChunk>() == 16 && offset_of!(SpaChunk, stride) == 8);
    assert!(
        size_of::<PwTime>() == 64
            && offset_of!(PwTime, delay) == 24
            && offset_of!(PwTime, buffered) == 40
    );
};

const PW_STREAM_STATE_ERROR: c_int = -1;
const PW_STREAM_STATE_UNCONNECTED: c_int = 0;
const PW_STREAM_STATE_CONNECTING: c_int = 1;
const PW_DIRECTION_OUTPUT: c_int = 1;
const PW_ID_ANY: u32 = u32::MAX;
/// Version of [`StreamEvents`] this file declares.
const PW_VERSION_STREAM_EVENTS: u32 = 2;
/// Period asked of the graph: 600 frames at 48 kHz.
const NODE_LATENCY: &std::ffi::CStr = c"600/48000";
const PW_STREAM_FLAG_AUTOCONNECT: c_int = 1;
const PW_STREAM_FLAG_MAP_BUFFERS: c_int = 1 << 2;
/// The process callback runs on the real-time thread.
const PW_STREAM_FLAG_RT_PROCESS: c_int = 1 << 4;
/// `AUTOCONNECT | MAP_BUFFERS | RT_PROCESS`.
const PW_STREAM_FLAGS: c_int = PW_STREAM_FLAG_AUTOCONNECT | PW_STREAM_FLAG_MAP_BUFFERS | PW_STREAM_FLAG_RT_PROCESS;

/// The `EnumFormat` object pod for interleaved 48 kHz stereo F32 (`FL`, `FR`), word for word what
/// `spa_format_audio_raw_build` produces.
static FORMAT_POD: [u32; 42] = {
    const OBJECT: u32 = 15;
    const ID: u32 = 3;
    const INT: u32 = 4;
    const ARRAY: u32 = 13;
    /// Bytes of the object pod after its own size and type words.
    const FORMAT_BODY_SIZE: u32 = 160;
    /// `SPA_TYPE_OBJECT_Format`.
    const FORMAT_OBJECT: u32 = 0x0004_0003;
    /// `SPA_PARAM_EnumFormat`.
    const ENUM_FORMAT: u32 = 3;
    /// Bytes of one identifier or integer value.
    const VALUE_SIZE: u32 = 4;
    /// Property keys (`enum spa_format`).
    const MEDIA_TYPE: u32 = 1;
    const MEDIA_SUBTYPE: u32 = 2;
    const AUDIO_FORMAT: u32 = 0x1_0001;
    const AUDIO_RATE: u32 = 0x1_0003;
    const AUDIO_CHANNELS: u32 = 0x1_0004;
    const AUDIO_POSITION: u32 = 0x1_0005;
    /// `SPA_MEDIA_TYPE_audio`.
    const AUDIO: u32 = 1;
    /// `SPA_MEDIA_SUBTYPE_raw`.
    const RAW: u32 = 1;
    /// `SPA_AUDIO_FORMAT_F32_LE`.
    const F32_LITTLE_ENDIAN: u32 = 283;
    /// Bytes of the position array: its child size and type words and two channels.
    const POSITION_BODY_SIZE: u32 = 16;
    /// `SPA_AUDIO_CHANNEL_FL`.
    const FRONT_LEFT: u32 = 3;
    /// `SPA_AUDIO_CHANNEL_FR`.
    const FRONT_RIGHT: u32 = 4;
    [
        FORMAT_BODY_SIZE,
        OBJECT,
        FORMAT_OBJECT,
        ENUM_FORMAT, // Format object, SPA_PARAM_EnumFormat
        MEDIA_TYPE,
        0,
        VALUE_SIZE,
        ID,
        AUDIO,
        0, // mediaType: audio
        MEDIA_SUBTYPE,
        0,
        VALUE_SIZE,
        ID,
        RAW,
        0, // mediaSubtype: raw
        AUDIO_FORMAT,
        0,
        VALUE_SIZE,
        ID,
        F32_LITTLE_ENDIAN,
        0, // format: F32 (little endian)
        AUDIO_RATE,
        0,
        VALUE_SIZE,
        INT,
        OUTPUT_RATE,
        0, // rate
        AUDIO_CHANNELS,
        0,
        VALUE_SIZE,
        INT,
        2,
        0, // channels
        AUDIO_POSITION,
        0,
        POSITION_BODY_SIZE,
        ARRAY,
        VALUE_SIZE,
        ID,
        FRONT_LEFT,
        FRONT_RIGHT, // position: [FL, FR]
    ]
};

static STREAM_EVENTS: StreamEvents = StreamEvents {
    version: PW_VERSION_STREAM_EVENTS,
    destroy: None,
    state_changed: Some(state_changed),
    control_info: None,
    io_changed: None,
    parameter_changed: None,
    add_buffer: None,
    remove_buffer: None,
    process: Some(process_pipewire),
    drained: None,
    command: None,
    trigger_done: None,
};

// ---- JACK ----

api!(Jack {
    jack_client_close: fn(Pointer) -> c_int;
    jack_activate: fn(Pointer) -> c_int;
    jack_deactivate: fn(Pointer) -> c_int;
    jack_get_sample_rate: fn(Pointer) -> u32;
    jack_set_process_callback: fn(Pointer, unsafe extern "C" fn(u32, Pointer) -> c_int, Pointer) -> c_int;
    jack_set_xrun_callback: fn(Pointer, unsafe extern "C" fn(Pointer) -> c_int, Pointer) -> c_int;
    jack_port_register: fn(Pointer, *const c_char, *const c_char, std::ffi::c_ulong, std::ffi::c_ulong) -> Pointer;
    jack_port_get_buffer: fn(Pointer, u32) -> *mut f32;
    jack_port_name: fn(Pointer) -> *const c_char;
    jack_get_ports: fn(Pointer, *const c_char, *const c_char, std::ffi::c_ulong) -> *mut *const c_char;
    jack_connect: fn(Pointer, *const c_char, *const c_char) -> c_int;
    jack_free: fn(Pointer);
    jack_port_get_latency_range: fn(Pointer, c_int, *mut [u32; 2]);
});

type ClientOpen = unsafe extern "C" fn(*const c_char, c_int, *mut c_int, ...) -> Pointer;

const JACK_NO_START_SERVER: c_int = 1;
const JACK_PORT_IS_OUTPUT: std::ffi::c_ulong = 2;
const JACK_PORT_IS_PHYSICAL_INPUT: std::ffi::c_ulong = 5;
const JACK_PLAYBACK_LATENCY: c_int = 1;
const JACK_AUDIO_TYPE: &std::ffi::CStr = c"32 bit float mono audio";

// ---- Client ----

enum Client {
    PipeWire {
        api: PipeWire,
        thread_loop: Pointer,
        stream: Pointer,
        running: bool,
    },
    Jack {
        api: Jack,
        client: Pointer,
        ports: [Pointer; 2],
        running: bool,
    },
}

/// What the JACK process callback needs: client, output ports, `jack_port_get_buffer` and
/// `jack_get_sample_rate`.
type JackProcess = (
    Pointer,
    [Pointer; 2],
    unsafe extern "C" fn(Pointer, u32) -> *mut f32,
    unsafe extern "C" fn(Pointer) -> u32,
);

/// Shared with the server's process thread through a stable heap address.
struct State {
    /// Touched only by the process callback, which the server serializes.
    mixer: UnsafeCell<Mixer>,
    started: AtomicBool,
    failed: AtomicBool,
    xrun: AtomicBool,
    /// Written before the client starts; read by the PipeWire callback.
    stream: UnsafeCell<Pointer>,
    dequeue: UnsafeCell<Option<unsafe extern "C" fn(Pointer) -> *mut PwBuffer>>,
    queue: UnsafeCell<Option<unsafe extern "C" fn(Pointer, *mut PwBuffer) -> c_int>>,
    jack: UnsafeCell<Option<JackProcess>>,
}

pub(super) struct Stream {
    client: Client,
    state: NonNull<State>,
    /// Set once the client is running; the stream then frees the state on drop.
    owned: bool,
    // Declared last: unloaded after the client is closed.
    _library: Library,
}

// SAFETY: The state's heap address is stable and its mixer is only touched by the server's
// serialized process callback; the control thread reads atomics and calls thread-safe API.
unsafe impl Send for Stream {}

pub(super) fn open(mixer: Mixer) -> Option<(Stream, &'static str)> {
    let mailbox = std::sync::Arc::clone(&mixer.mailbox);
    let state = NonNull::from(Box::leak(Box::new(State {
        mixer: UnsafeCell::new(mixer),
        started: AtomicBool::new(false),
        failed: AtomicBool::new(false),
        xrun: AtomicBool::new(false),
        stream: UnsafeCell::new(ptr::null_mut()),
        dequeue: UnsafeCell::new(None),
        queue: UnsafeCell::new(None),
        jack: UnsafeCell::new(None),
    })));
    // `LUMINA_AUDIO_BACKEND=jack` (or `pipewire`) pins one client, for testing either path.
    let only = std::env::var("LUMINA_AUDIO_BACKEND")
        .ok()
        .map(|s| s.to_ascii_lowercase());
    for (jack, name) in [(false, "PipeWire"), (true, "JACK")] {
        if only
            .as_deref()
            .is_some_and(|o| o != name.to_ascii_lowercase())
        {
            continue;
        }
        // SAFETY: `state` is live and owned here; a failed open closes its client.
        if let Some(mut stream) = unsafe {
            if jack {
                open_jack(state)
            } else {
                open_pipewire(state)
            }
        } {
            stream.owned = true;
            return Some((stream, name));
        }
        mailbox.statistics
            .frames
            .store(0, std::sync::atomic::Ordering::Relaxed);
        // SAFETY: no client holds the state any more.
        unsafe {
            let s = state.as_ref();
            s.started.store(false, Ordering::Relaxed);
            s.failed.store(false, Ordering::Relaxed);
        }
    }
    // SAFETY: neither client retained the pointer.
    drop(unsafe { Box::from_raw(state.as_ptr()) });
    eprintln!("Audio unavailable. Could not start PipeWire or JACK.");
    None
}

/// How often [`wait_started`] looks for the first process callback.
const START_POLLS: usize = 200;
const START_POLL_MILLISECONDS: u64 = 5;

/// Waits up to a second for the first process callback: connecting alone does not prove that a
/// sink is pulling audio.
fn wait_started(state: &State) -> bool {
    for _ in 0..START_POLLS {
        if state.failed.load(Ordering::Acquire) {
            return false;
        }
        if state.started.load(Ordering::Acquire) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(START_POLL_MILLISECONDS));
    }
    false
}

/// # Safety
/// `state` must stay live until the returned stream is dropped.
unsafe fn open_pipewire(state: NonNull<State>) -> Option<Stream> {
    static INIT: Once = Once::new();
    let library = Library::open("libpipewire-0.3.so.0")?;
    let pipe_wire = PipeWire::load(&library)?;
    // SAFETY: the prototype matches `pw_properties_new`.
    let properties_new: PropertiesNew = unsafe { library.get("pw_properties_new")? };
    // Process-wide initialization; plugins are never unloaded underneath other clients.
    INIT.call_once(|| {
        if let Some(resident_library) = Library::open("libpipewire-0.3.so.0") {
            // SAFETY: pw_init accepts null argc/argv.
            unsafe { (pipe_wire.pw_init)(ptr::null_mut(), ptr::null_mut()) };
            std::mem::forget(resident_library);
        }
    });
    // SAFETY: plain C calls with valid NUL-terminated strings; results are checked.
    unsafe {
        let thread_loop = (pipe_wire.pw_thread_loop_new)(c"lumina-audio".as_ptr(), ptr::null_mut());
        if thread_loop.is_null() {
            return None;
        }
        let mut stream = Stream {
            client: Client::PipeWire {
                api: pipe_wire,
                thread_loop,
                stream: ptr::null_mut(),
                running: false,
            },
            state,
            owned: false,
            _library: library,
        };
        let Client::PipeWire {
            api: pipe_wire,
            stream: handle,
            running,
            ..
        } = &mut stream.client
        else {
            unreachable!()
        };
        let properties = properties_new(
            c"media.type".as_ptr(),
            c"Audio".as_ptr(),
            c"media.category".as_ptr(),
            c"Playback".as_ptr(),
            c"media.role".as_ptr(),
            c"Game".as_ptr(),
            c"node.name".as_ptr(),
            c"Lumina".as_ptr(),
            c"node.latency".as_ptr(),
            NODE_LATENCY.as_ptr(),
            ptr::null::<c_char>(),
        );
        if properties.is_null() {
            return None;
        }
        let s = state.as_ptr();
        *handle = (pipe_wire.pw_stream_new_simple)(
            (pipe_wire.pw_thread_loop_get_loop)(thread_loop),
            c"Lumina".as_ptr(),
            properties,
            &raw const STREAM_EVENTS,
            s.cast(),
        );
        if handle.is_null() {
            return None;
        }
        *(*s).stream.get() = *handle;
        *(*s).dequeue.get() = Some(pipe_wire.pw_stream_dequeue_buffer);
        *(*s).queue.get() = Some(pipe_wire.pw_stream_queue_buffer);
        let parameters = [FORMAT_POD.as_ptr()];
        if (pipe_wire.pw_stream_connect)(
            *handle,
            PW_DIRECTION_OUTPUT,
            PW_ID_ANY,
            PW_STREAM_FLAGS,
            parameters.as_ptr(),
            1,
        ) < 0
            || (pipe_wire.pw_thread_loop_start)(thread_loop) < 0
        {
            return None;
        }
        *running = true;
        wait_started(state.as_ref()).then_some(stream)
    }
}

unsafe extern "C" fn state_changed(data: Pointer, old: c_int, state: c_int, _error: *const c_char) {
    // SAFETY: `data` is the live state registered with the stream.
    let s = unsafe { &*data.cast::<State>() };
    if state == PW_STREAM_STATE_ERROR
        || (state == PW_STREAM_STATE_UNCONNECTED && old >= PW_STREAM_STATE_CONNECTING)
    {
        s.failed.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn process_pipewire(data: Pointer) {
    // SAFETY: `data` is the live state; the process callback is serialized, so the mixer and
    // the function pointers (written before connect) are not aliased mutably.
    unsafe {
        let s = &*data.cast::<State>();
        let mixer = &mut *s.mixer.get();
        let stream = *s.stream.get();
        let (Some(dequeue), Some(queue)) = (*s.dequeue.get(), *s.queue.get()) else {
            return;
        };
        let b = dequeue(stream);
        if b.is_null() {
            mixer.mailbox.statistics.errors.fetch_add(1, Ordering::Relaxed);
            return;
        }
        let stride = size_of::<[f32; 2]>() as u32;
        let d = &mut *(*(*b).buffer).datas;
        let mut n = d.maxsize / stride;
        if (*b).requested != 0 && (*b).requested < u64::from(n) {
            n = (*b).requested as u32;
        }
        if d.data.is_null() || n == 0 {
            n = 0;
            mixer.mailbox.statistics.errors.fetch_add(1, Ordering::Relaxed);
        } else {
            // PipeWire negotiated interleaved stereo F32 and bounded n to the mapped size.
            let out = std::slice::from_raw_parts_mut(d.data.cast::<[f32; 2]>(), n as usize);
            mixer.render(out);
            s.started.store(true, Ordering::Release);
        }
        let chunk = &mut *d.chunk;
        chunk.offset = 0;
        chunk.stride = stride as i32;
        chunk.size = n * stride;
        (*b).size = u64::from(n);
        if queue(stream, b) < 0 {
            mixer.mailbox.statistics.errors.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// # Safety
/// `state` must stay live until the returned stream is dropped.
unsafe fn open_jack(state: NonNull<State>) -> Option<Stream> {
    let library = Library::open("libjack.so.0")?;
    let jack = Jack::load(&library)?;
    // SAFETY: the prototype matches `jack_client_open`.
    let client_open: ClientOpen = unsafe { library.get("jack_client_open")? };
    // SAFETY: plain C calls with valid arguments; results are checked.
    unsafe {
        let mut status = 0;
        let client = client_open(c"Lumina".as_ptr(), JACK_NO_START_SERVER, &raw mut status);
        if client.is_null() {
            return None;
        }
        let mut stream = Stream {
            client: Client::Jack {
                api: jack,
                client,
                ports: [ptr::null_mut(); 2],
                running: false,
            },
            state,
            owned: false,
            _library: library,
        };
        let Client::Jack {
            api: jack,
            ports,
            running,
            ..
        } = &mut stream.client
        else {
            unreachable!()
        };
        for (port, name) in ports.iter_mut().zip([c"left", c"right"]) {
            *port = (jack.jack_port_register)(
                client,
                name.as_ptr(),
                JACK_AUDIO_TYPE.as_ptr(),
                JACK_PORT_IS_OUTPUT,
                0,
            );
            if port.is_null() {
                return None;
            }
        }
        let s = state.as_ptr();
        *(*s).jack.get() = Some((
            client,
            *ports,
            jack.jack_port_get_buffer,
            jack.jack_get_sample_rate,
        ));
        if (jack.jack_set_process_callback)(client, process_jack, s.cast()) != 0
            || (jack.jack_set_xrun_callback)(client, jack_xrun, s.cast()) != 0
            || (jack.jack_activate)(client) != 0
        {
            return None;
        }
        *running = true;
        // Leave the ports unconnected on graphs with no hardware sink, for manual patching.
        let physical = (jack.jack_get_ports)(
            client,
            ptr::null(),
            JACK_AUDIO_TYPE.as_ptr(),
            JACK_PORT_IS_PHYSICAL_INPUT,
        );
        if !physical.is_null() {
            for (i, port) in ports.iter().enumerate() {
                let target = *physical.add(i);
                if target.is_null() {
                    break;
                }
                (jack.jack_connect)(client, (jack.jack_port_name)(*port), target);
            }
            (jack.jack_free)(physical.cast());
        }
        wait_started(state.as_ref()).then_some(stream)
    }
}

unsafe extern "C" fn jack_xrun(data: Pointer) -> c_int {
    // SAFETY: `data` is the live state.
    unsafe { &*data.cast::<State>() }
        .xrun
        .store(true, Ordering::Relaxed);
    0
}

unsafe extern "C" fn process_jack(frames: u32, data: Pointer) -> c_int {
    // SAFETY: `data` is the live state and JACK serializes process callbacks. The port
    // buffers are distinct, writable and `frames` samples long.
    unsafe {
        let s = &*data.cast::<State>();
        let Some((client, ports, get_buffer, sample_rate)) = *s.jack.get() else {
            return 1;
        };
        let (l, r) = (get_buffer(ports[0], frames), get_buffer(ports[1], frames));
        if l.is_null() || r.is_null() {
            return 1;
        }
        let mixer = &mut *s.mixer.get();
        if s.xrun.swap(false, Ordering::Relaxed) {
            mixer.mailbox.statistics.errors.fetch_add(1, Ordering::Relaxed);
        }
        let rate = sample_rate(client);
        let n = frames as usize;
        let (l, r) = (
            std::slice::from_raw_parts_mut(l, n),
            std::slice::from_raw_parts_mut(r, n),
        );
        mixer.begin(n, rate);
        for (l, r) in l.iter_mut().zip(r) {
            [*l, *r] = mixer.at_rate(rate);
        }
        s.started.store(true, Ordering::Release);
    }
    0
}

/// Server delay and extra stream queue in milliseconds. Neither is an input-to-speaker figure.
pub(super) fn delay(stream: &Stream) -> (Option<f64>, Option<f64>) {
    match &stream.client {
        Client::PipeWire {
            api: pipe_wire,
            stream: handle,
            ..
        } => {
            let mut t = PwTime::default();
            // SAFETY: the stream is live and `t` is writable for `size_of` bytes.
            if unsafe { (pipe_wire.pw_stream_get_time_n)(*handle, &raw mut t, size_of::<PwTime>()) } < 0
                || t.rate_denominator == 0
            {
                return (None, None);
            }
            let graph = t.delay as f64 * MILLISECONDS_PER_SECOND * f64::from(t.rate_numerator) / f64::from(t.rate_denominator);
            let queue = (t.queued + t.buffered) as f64 * MILLISECONDS_PER_SECOND / f64::from(OUTPUT_RATE);
            (Some(graph), Some(queue))
        }
        Client::Jack {
            api: jack, client, ports, ..
        } => {
            let (mut l, mut r) = ([0u32; 2], [0u32; 2]);
            // SAFETY: the client and ports are live; the ranges are writable.
            let rate = unsafe {
                (jack.jack_port_get_latency_range)(ports[0], JACK_PLAYBACK_LATENCY, &raw mut l);
                (jack.jack_port_get_latency_range)(ports[1], JACK_PLAYBACK_LATENCY, &raw mut r);
                (jack.jack_get_sample_rate)(*client)
            };
            if rate == 0 || (l[1] == 0 && r[1] == 0) {
                return (None, None);
            }
            (
                Some(f64::from(l[1].max(r[1])) * MILLISECONDS_PER_SECOND / f64::from(rate)),
                None,
            )
        }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // SAFETY: stopping the loop or deactivating the client joins the process thread before
        // the state it points at is freed; the library stays loaded until after this.
        unsafe {
            match &self.client {
                Client::PipeWire {
                    api: pipe_wire,
                    thread_loop,
                    stream,
                    running,
                } => {
                    if *running {
                        (pipe_wire.pw_thread_loop_stop)(*thread_loop);
                    }
                    if !stream.is_null() {
                        (pipe_wire.pw_stream_destroy)(*stream);
                    }
                    (pipe_wire.pw_thread_loop_destroy)(*thread_loop);
                }
                Client::Jack {
                    api: jack,
                    client,
                    running,
                    ..
                } => {
                    if *running {
                        (jack.jack_deactivate)(*client);
                    }
                    (jack.jack_client_close)(*client);
                }
            }
            if self.owned {
                drop(Box::from_raw(self.state.as_ptr()));
            }
        }
    }
}
