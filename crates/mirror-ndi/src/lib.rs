//! Sends frames over NDI to OBS (through the DistroAV plugin).
//!
//! The NDI runtime is loaded when the app starts, never linked, so Mirror
//! starts without it (showing why the output is unavailable) and doesn't
//! redistribute it.
//! This is the only crate allowed `unsafe`: every block is a call into the
//! NDI library, and each says why it's sound.

#![allow(unsafe_code, reason = "calls into the NDI runtime's C API")]

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::PathBuf;
use std::sync::Arc;

use libloading::Library;
use mirror_core::layout::Size;

/// NDI's `FourCC` code for 8-bit BGRA: the bytes `BGRA`, little-endian.
const FOURCC_BGRA: u32 = u32::from_le_bytes(*b"BGRA");
const FRAME_FORMAT_PROGRESSIVE: c_int = 1;
/// Ask NDI to fill in the timecode.
const TIMECODE_SYNTHESIZE: i64 = i64::MAX;
const RECV_COLOR_BGRX_BGRA: c_int = 0;
const RECV_BANDWIDTH_HIGHEST: c_int = 100;
const FRAME_TYPE_VIDEO: c_int = 1;

#[repr(C)]
struct SendCreate {
    name: *const c_char,
    groups: *const c_char,
    /// C `bool`: 1 to let NDI pace frames to the frame rate.
    clock_video: u8,
    clock_audio: u8,
}

#[repr(C)]
struct VideoFrame {
    xres: c_int,
    yres: c_int,
    four_cc: u32,
    frame_rate_n: c_int,
    frame_rate_d: c_int,
    picture_aspect_ratio: f32,
    frame_format_type: c_int,
    timecode: i64,
    data: *mut u8,
    line_stride_in_bytes: c_int,
    metadata: *const c_char,
    timestamp: i64,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Source {
    name: *const c_char,
    url_address: *const c_char,
}

#[repr(C)]
struct FindCreate {
    show_local_sources: u8,
    groups: *const c_char,
    extra_ips: *const c_char,
}

#[repr(C)]
struct RecvCreate {
    source: Source,
    color_format: c_int,
    bandwidth: c_int,
    allow_video_fields: u8,
    name: *const c_char,
}

type Instance = *mut c_void;

/// The NDI functions Mirror uses, resolved from the runtime.
struct Api {
    destroy: unsafe extern "C" fn(),
    send_create: unsafe extern "C" fn(*const SendCreate) -> Instance,
    send_destroy: unsafe extern "C" fn(Instance),
    send_video: unsafe extern "C" fn(Instance, *const VideoFrame),
    send_connections: unsafe extern "C" fn(Instance, u32) -> c_int,
    find_create: unsafe extern "C" fn(*const FindCreate) -> Instance,
    find_wait: unsafe extern "C" fn(Instance, u32) -> u8,
    find_sources: unsafe extern "C" fn(Instance, *mut u32) -> *const Source,
    find_destroy: unsafe extern "C" fn(Instance),
    recv_create: unsafe extern "C" fn(*const RecvCreate) -> Instance,
    recv_capture:
        unsafe extern "C" fn(Instance, *mut VideoFrame, *mut c_void, *mut c_void, u32) -> c_int,
    recv_free_video: unsafe extern "C" fn(Instance, *const VideoFrame),
    recv_destroy: unsafe extern "C" fn(Instance),
}

/// A loaded, initialised NDI runtime. Shared by senders and receivers.
pub struct Ndi {
    api: Api,
    // Declared last: dropped after `api`'s function pointers are no longer used.
    _library: Library,
}

impl std::fmt::Debug for Ndi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Ndi")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("the NDI runtime isn't installed (looked for {0})")]
    NotInstalled(String),
    #[error("the NDI runtime is missing {0}: update NDI")]
    Incomplete(String),
    #[error("NDI doesn't support this CPU")]
    Unsupported,
}

#[derive(Debug, thiserror::Error)]
pub enum SendError {
    #[error("NDI could not create a sender called {0:?}")]
    Create(String),
    #[error("a {0}x{1} frame needs {2} bytes")]
    FrameSize(u32, u32, usize),
}

impl Ndi {
    /// Loads the runtime from where NDI installs it.
    pub fn load() -> Result<Arc<Self>, LoadError> {
        let candidates = candidates();
        let library = candidates
            .iter()
            // SAFETY: loading the NDI runtime runs its initialisers, which
            // have no preconditions; the path comes from NDI's documented
            // install locations.
            .find_map(|path| unsafe { Library::new(path) }.ok())
            .ok_or_else(|| {
                let looked = candidates.iter().map(|p| p.display().to_string());
                LoadError::NotInstalled(looked.collect::<Vec<_>>().join(", "))
            })?;
        let api = Api {
            destroy: symbol(&library, c"NDIlib_destroy")?,
            send_create: symbol(&library, c"NDIlib_send_create")?,
            send_destroy: symbol(&library, c"NDIlib_send_destroy")?,
            send_video: symbol(&library, c"NDIlib_send_send_video_v2")?,
            send_connections: symbol(&library, c"NDIlib_send_get_no_connections")?,
            find_create: symbol(&library, c"NDIlib_find_create_v2")?,
            find_wait: symbol(&library, c"NDIlib_find_wait_for_sources")?,
            find_sources: symbol(&library, c"NDIlib_find_get_current_sources")?,
            find_destroy: symbol(&library, c"NDIlib_find_destroy")?,
            recv_create: symbol(&library, c"NDIlib_recv_create_v3")?,
            recv_capture: symbol(&library, c"NDIlib_recv_capture_v2")?,
            recv_free_video: symbol(&library, c"NDIlib_recv_free_video_v2")?,
            recv_destroy: symbol(&library, c"NDIlib_recv_destroy")?,
        };
        let initialize: unsafe extern "C" fn() -> u8 = symbol(&library, c"NDIlib_initialize")?;
        // SAFETY: `NDIlib_initialize` takes no arguments and may be called at any time.
        if unsafe { initialize() } == 0 {
            return Err(LoadError::Unsupported);
        }
        Ok(Arc::new(Self {
            api,
            _library: library,
        }))
    }
}

impl Drop for Ndi {
    fn drop(&mut self) {
        // SAFETY: every sender and receiver holds an `Arc<Ndi>`, so none is
        // alive when the last reference drops; destroying is then allowed.
        unsafe { (self.api.destroy)() }
    }
}

fn symbol<T: Copy>(library: &Library, name: &CStr) -> Result<T, LoadError> {
    // SAFETY: each call site names the C signature NDI documents for `name`.
    let found = unsafe { library.get::<T>(name.to_bytes_with_nul()) };
    found
        .map(|symbol| *symbol)
        .map_err(|_| LoadError::Incomplete(name.to_string_lossy().into_owned()))
}

/// Where NDI installs its runtime on each platform.
fn candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for variable in ["NDI_RUNTIME_DIR_V6", "NDI_RUNTIME_DIR_V5"] {
        if let Some(dir) = std::env::var_os(variable) {
            let dir = PathBuf::from(dir);
            paths.push(dir.join("Processing.NDI.Lib.x64.dll"));
            paths.push(dir.join("libndi.so.6"));
        }
    }
    if cfg!(windows) {
        paths.push(PathBuf::from("Processing.NDI.Lib.x64.dll"));
    } else if cfg!(target_os = "macos") {
        paths.push(PathBuf::from("/usr/local/lib/libndi.dylib"));
    } else {
        paths.push(PathBuf::from("libndi.so.6"));
        paths.push(PathBuf::from("libndi.so.5"));
    }
    paths
}

/// An NDI source that OBS can pick up.
pub struct Sender {
    ndi: Arc<Ndi>,
    instance: Instance,
    _name: CString,
}

impl std::fmt::Debug for Sender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sender")
    }
}

// SAFETY: NDI senders may be used from any thread, one call at a time;
// `&mut self` on `send` guarantees that.
unsafe impl Send for Sender {}

impl Sender {
    /// Announces a source called `name` on the network.
    pub fn new(ndi: Arc<Ndi>, name: &str) -> Result<Self, SendError> {
        let c_name = CString::new(name).map_err(|_| SendError::Create(name.to_owned()))?;
        let settings = SendCreate {
            name: c_name.as_ptr(),
            groups: std::ptr::null(),
            clock_video: 0,
            clock_audio: 0,
        };
        // SAFETY: `settings` and the name it points to outlive the call.
        let instance = unsafe { (ndi.api.send_create)(&raw const settings) };
        if instance.is_null() {
            return Err(SendError::Create(name.to_owned()));
        }
        Ok(Self {
            ndi,
            instance,
            _name: c_name,
        })
    }

    /// Sends one BGRA frame. Returns once NDI has taken its copy.
    pub fn send(&mut self, bgra: &[u8], size: Size) -> Result<(), SendError> {
        let expected = usize::try_from(u64::from(size.width) * u64::from(size.height) * 4)
            .unwrap_or(usize::MAX);
        let (Ok(width), Ok(height), Ok(stride)) = (
            c_int::try_from(size.width),
            c_int::try_from(size.height),
            c_int::try_from(u64::from(size.width) * 4),
        ) else {
            return Err(SendError::FrameSize(size.width, size.height, expected));
        };
        if bgra.len() != expected {
            return Err(SendError::FrameSize(size.width, size.height, expected));
        }
        let frame = VideoFrame {
            xres: width,
            yres: height,
            four_cc: FOURCC_BGRA,
            frame_rate_n: 30_000,
            frame_rate_d: 1_001,
            picture_aspect_ratio: 0.0,
            frame_format_type: FRAME_FORMAT_PROGRESSIVE,
            timecode: TIMECODE_SYNTHESIZE,
            // NDI only reads the frame; the C API just isn't const-correct.
            data: bgra.as_ptr().cast_mut(),
            line_stride_in_bytes: stride,
            metadata: std::ptr::null(),
            timestamp: 0,
        };
        // SAFETY: `frame` describes `bgra` exactly (checked above), and the
        // synchronous send returns before `bgra` can be dropped.
        unsafe { (self.ndi.api.send_video)(self.instance, &raw const frame) };
        Ok(())
    }

    /// How many receivers (OBS, monitors) are connected.
    #[must_use]
    pub fn connections(&self) -> u32 {
        // SAFETY: `instance` is a live sender; a zero timeout returns at once.
        let count = unsafe { (self.ndi.api.send_connections)(self.instance, 0) };
        u32::try_from(count).unwrap_or(0)
    }
}

impl Drop for Sender {
    fn drop(&mut self) {
        // SAFETY: `instance` came from `send_create` and is destroyed once.
        unsafe { (self.ndi.api.send_destroy)(self.instance) }
    }
}

/// Receives frames from an NDI source. Used to check Mirror's own output.
pub struct Receiver {
    ndi: Arc<Ndi>,
    finder: Instance,
    instance: Instance,
}

impl std::fmt::Debug for Receiver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Receiver")
    }
}

/// A received frame, in BGRA.
#[derive(Debug)]
pub struct Received {
    pub size: Size,
    pub bgra: Vec<u8>,
}

impl Receiver {
    /// Connects to the first source whose name ends with `(name)`, waiting
    /// up to `timeout_ms` for it to appear.
    #[must_use]
    pub fn connect(ndi: Arc<Ndi>, name: &str, timeout_ms: u32) -> Option<Self> {
        let find = FindCreate {
            show_local_sources: 1,
            groups: std::ptr::null(),
            extra_ips: std::ptr::null(),
        };
        // SAFETY: `find` outlives the call.
        let finder = unsafe { (ndi.api.find_create)(&raw const find) };
        if finder.is_null() {
            return None;
        }
        let suffix = format!("({name})");
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.into());
        while std::time::Instant::now() < deadline {
            // SAFETY: `finder` is live; waiting has no other preconditions.
            unsafe { (ndi.api.find_wait)(finder, 500) };
            let mut count = 0_u32;
            // SAFETY: `finder` is live; NDI owns the returned array until the next call.
            let sources = unsafe { (ndi.api.find_sources)(finder, &raw mut count) };
            let sources = if sources.is_null() {
                &[][..]
            } else {
                // SAFETY: NDI returns `count` contiguous sources at `sources`.
                unsafe { std::slice::from_raw_parts(sources, usize::try_from(count).unwrap_or(0)) }
            };
            let found = sources.iter().find(|source| {
                // SAFETY: source names are NUL-terminated strings owned by NDI.
                !source.name.is_null()
                    && unsafe { CStr::from_ptr(source.name) }
                        .to_string_lossy()
                        .ends_with(&suffix)
            });
            if let Some(source) = found {
                let settings = RecvCreate {
                    source: *source,
                    color_format: RECV_COLOR_BGRX_BGRA,
                    bandwidth: RECV_BANDWIDTH_HIGHEST,
                    allow_video_fields: 0,
                    name: std::ptr::null(),
                };
                // SAFETY: `settings` and the source strings it points to stay
                // valid for the call (the finder is still alive).
                let instance = unsafe { (ndi.api.recv_create)(&raw const settings) };
                if instance.is_null() {
                    break;
                }
                return Some(Self {
                    ndi,
                    finder,
                    instance,
                });
            }
        }
        // SAFETY: `finder` came from `find_create` and is destroyed once.
        unsafe { (ndi.api.find_destroy)(finder) };
        None
    }

    /// The next video frame, waiting up to `timeout_ms`.
    #[must_use]
    pub fn next_frame(&mut self, timeout_ms: u32) -> Option<Received> {
        let mut frame = VideoFrame {
            xres: 0,
            yres: 0,
            four_cc: 0,
            frame_rate_n: 0,
            frame_rate_d: 0,
            picture_aspect_ratio: 0.0,
            frame_format_type: 0,
            timecode: 0,
            data: std::ptr::null_mut(),
            line_stride_in_bytes: 0,
            metadata: std::ptr::null(),
            timestamp: 0,
        };
        let null = std::ptr::null_mut();
        // SAFETY: `instance` is live; audio and metadata are not requested.
        let kind = unsafe {
            (self.ndi.api.recv_capture)(self.instance, &raw mut frame, null, null, timeout_ms)
        };
        if kind != FRAME_TYPE_VIDEO {
            return None;
        }
        let width = u32::try_from(frame.xres).unwrap_or(0);
        let height = u32::try_from(frame.yres).unwrap_or(0);
        let stride = usize::try_from(frame.line_stride_in_bytes).unwrap_or(0);
        let row = usize::try_from(width).unwrap_or(0) * 4;
        let mut bgra = Vec::with_capacity(row * usize::try_from(height).unwrap_or(0));
        if !frame.data.is_null() && stride >= row {
            for y in 0..usize::try_from(height).unwrap_or(0) {
                // NDI gives `height` rows of `stride` bytes at `data`, valid
                // until the frame is freed below.
                let start = frame.data.wrapping_add(y * stride);
                // SAFETY: as above: `start` begins a row of at least `row` bytes.
                let line = unsafe { std::slice::from_raw_parts(start, row) };
                bgra.extend_from_slice(line);
            }
        }
        // SAFETY: `frame` was filled by `recv_capture` on this receiver and is freed once.
        unsafe { (self.ndi.api.recv_free_video)(self.instance, &raw const frame) };
        Some(Received {
            size: Size { width, height },
            bgra,
        })
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        // SAFETY: both came from their create calls and are destroyed once.
        unsafe { (self.ndi.api.recv_destroy)(self.instance) };
        // SAFETY: as above.
        unsafe { (self.ndi.api.find_destroy)(self.finder) };
    }
}
