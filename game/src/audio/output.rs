//! Cross-platform real-time stereo PCM audio output thread with safe headless fallback.
//!
//! - Windows: links standard `winmm` (`waveOut`) using 4 pinned 512-frame PCM buffers (~42 ms ring).
//! - Linux: dynamically loads `libpulse-simple.so.0` or `libasound.so.2` via `libloading` so CI and
//!   headless environments compile with zero system audio dev packages.
//! - macOS: links `AudioToolbox` (`AudioQueue`).
//! - Fallback: runs quietly without failing if no device exists or `GAME_AUDIO=off` is set.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::thread::JoinHandle;

pub const FRAMES_PER_BUFFER: usize = 512;

/// Trait implemented by the audio mixer running on the background output thread.
pub trait AudioRender<Cmd>: Send + 'static {
    fn handle(&mut self, cmd: Cmd);
    fn render(&mut self, out_interleaved_i16: &mut [i16]);
}

/// Handle to the background audio thread; stops and joins cleanly on drop.
pub struct OutputThread {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl OutputThread {
    pub fn start<Cmd: Send + 'static, R: AudioRender<Cmd>>(rx: Receiver<Cmd>, mut renderer: R) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let disabled = audio_disabled();

        let handle = std::thread::Builder::new()
            .name("fp-audio".into())
            .spawn(move || {
                if !disabled && try_run_backend(&stop_flag, &rx, &mut renderer) {
                    return;
                }
                // Headless / silent fallback: drain messages cleanly until shutdown.
                while !stop_flag.load(Ordering::Relaxed) {
                    while rx.try_recv().is_ok() {}
                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
            })
            .ok();

        Self { stop, handle }
    }
}

impl Drop for OutputThread {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn audio_disabled() -> bool {
    if let Ok(raw) = std::env::var("GAME_AUDIO") {
        let v = raw.trim().to_ascii_lowercase();
        if matches!(v.as_str(), "0" | "off" | "none" | "false") {
            return true;
        }
    }
    // Automated scripts (other than interactive `prefill`) run headless checks and benchmarks.
    std::env::var("GAME_SCRIPT").is_ok_and(|s| s != "prefill")
}

#[cfg(target_os = "windows")]
fn try_run_backend<Cmd, R: AudioRender<Cmd>>(stop: &AtomicBool, rx: &Receiver<Cmd>, renderer: &mut R) -> bool {
    windows_wave::run(stop, rx, renderer)
}

#[cfg(target_os = "linux")]
fn try_run_backend<Cmd, R: AudioRender<Cmd>>(stop: &AtomicBool, rx: &Receiver<Cmd>, renderer: &mut R) -> bool {
    linux_audio::run(stop, rx, renderer)
}

#[cfg(target_os = "macos")]
fn try_run_backend<Cmd, R: AudioRender<Cmd>>(stop: &AtomicBool, rx: &Receiver<Cmd>, renderer: &mut R) -> bool {
    macos_audio::run(stop, rx, renderer)
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn try_run_backend<Cmd, R: AudioRender<Cmd>>(_stop: &AtomicBool, _rx: &Receiver<Cmd>, _renderer: &mut R) -> bool {
    false
}

#[cfg(target_os = "windows")]
mod windows_wave {
    use super::{AudioRender, FRAMES_PER_BUFFER};
    use crate::audio::synth::SAMPLE_RATE;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::Receiver;
    use std::time::Duration;

    const NUM_BUFFERS: usize = 4;
    const WAVE_MAPPER: u32 = u32::MAX;
    const WAVE_FORMAT_PCM: u16 = 1;
    const CALLBACK_NULL: u32 = 0;
    const WHDR_DONE: u32 = 0x0000_0001;

    #[repr(C)]
    struct WaveFormatEx {
        format_tag: u16,
        channels: u16,
        samples_per_sec: u32,
        avg_bytes_per_sec: u32,
        block_align: u16,
        bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        data: *mut u8,
        buffer_length: u32,
        bytes_recorded: u32,
        user: usize,
        flags: u32,
        loops: u32,
        next: *mut WaveHdr,
        reserved: usize,
    }

    #[link(name = "winmm")]
    unsafe extern "system" {
        fn waveOutOpen(phwo: *mut *mut c_void, device_id: u32, pwfx: *const WaveFormatEx, callback: usize, instance: usize, flags: u32) -> u32;
        fn waveOutPrepareHeader(hwo: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutUnprepareHeader(hwo: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutWrite(hwo: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutReset(hwo: *mut c_void) -> u32;
        fn waveOutClose(hwo: *mut c_void) -> u32;
    }

    pub fn run<Cmd, R: AudioRender<Cmd>>(stop: &AtomicBool, rx: &Receiver<Cmd>, renderer: &mut R) -> bool {
        let sr = SAMPLE_RATE as u32;
        let wfx = WaveFormatEx {
            format_tag: WAVE_FORMAT_PCM,
            channels: 2,
            samples_per_sec: sr,
            avg_bytes_per_sec: sr * 4,
            block_align: 4,
            bits_per_sample: 16,
            cb_size: 0,
        };
        let mut handle: *mut c_void = std::ptr::null_mut();
        // SAFETY: `wfx` and `handle` are valid stack locals for the synchronous open call.
        let rc = unsafe { waveOutOpen(&mut handle, WAVE_MAPPER, &wfx, 0, 0, CALLBACK_NULL) };
        if rc != 0 || handle.is_null() {
            return false;
        }

        let samples_per_buf = FRAMES_PER_BUFFER * 2;
        let mut buffers: Vec<Vec<i16>> = (0..NUM_BUFFERS).map(|_| vec![0i16; samples_per_buf]).collect();
        let mut headers: Vec<Box<WaveHdr>> = buffers
            .iter_mut()
            .map(|buf| {
                Box::new(WaveHdr {
                    data: buf.as_mut_ptr().cast::<u8>(),
                    buffer_length: (samples_per_buf * size_of::<i16>()) as u32,
                    bytes_recorded: 0,
                    user: 0,
                    flags: 0,
                    loops: 0,
                    next: std::ptr::null_mut(),
                    reserved: 0,
                })
            })
            .collect();

        let hdr_size = size_of::<WaveHdr>() as u32;
        for (buf, hdr) in buffers.iter_mut().zip(headers.iter_mut()) {
            // SAFETY: `hdr` and `buf` are pinned in place for the lifetime of this function and
            // unprepared/reset before being dropped.
            if unsafe { waveOutPrepareHeader(handle, &mut **hdr, hdr_size) } != 0 {
                unsafe {
                    waveOutReset(handle);
                    waveOutClose(handle);
                }
                return false;
            }
            while let Ok(cmd) = rx.try_recv() {
                renderer.handle(cmd);
            }
            renderer.render(buf);
            let _ = unsafe { waveOutWrite(handle, &mut **hdr, hdr_size) };
        }

        let mut idx = 0usize;
        while !stop.load(Ordering::Relaxed) {
            // SAFETY: `waveOut` asynchronously updates `flags` on the pinned `WaveHdr`.
            let flags = unsafe { std::ptr::read_volatile(&headers[idx].flags) };
            if (flags & WHDR_DONE) == 0 {
                std::thread::sleep(Duration::from_millis(2));
                continue;
            }
            while let Ok(cmd) = rx.try_recv() {
                renderer.handle(cmd);
            }
            renderer.render(&mut buffers[idx]);
            // SAFETY: this buffer just completed playback (`WHDR_DONE`), so we own its sample slice
            // again until `waveOutWrite` re-submits it.
            let _ = unsafe { waveOutWrite(handle, &mut *headers[idx], hdr_size) };
            idx = (idx + 1) % NUM_BUFFERS;
        }

        // SAFETY: reset marks all queued headers done before unpreparing and freeing buffers.
        unsafe {
            waveOutReset(handle);
            for hdr in &mut headers {
                waveOutUnprepareHeader(handle, &mut **hdr, hdr_size);
            }
            waveOutClose(handle);
        }
        true
    }
}

#[cfg(target_os = "linux")]
mod linux_audio {
    use super::{AudioRender, FRAMES_PER_BUFFER};
    use crate::audio::synth::SAMPLE_RATE;
    use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::Receiver;

    #[repr(C)]
    struct PaSampleSpec {
        format: c_int,
        rate: c_uint,
        channels: u8,
    }

    /// `pa_buffer_attr`: byte counts, where `u32::MAX` asks for the server's default.
    #[repr(C)]
    struct PaBufferAttr {
        maxlength: u32,
        tlength: u32,
        prebuf: u32,
        minreq: u32,
        fragsize: u32,
    }

    const PA_STREAM_PLAYBACK: c_int = 1;
    const PA_SAMPLE_S16LE: c_int = 3;

    pub fn run<Cmd, R: AudioRender<Cmd>>(stop: &AtomicBool, rx: &Receiver<Cmd>, renderer: &mut R) -> bool {
        if try_pulse(stop, rx, renderer) {
            return true;
        }
        try_alsa(stop, rx, renderer)
    }

    fn try_pulse<Cmd, R: AudioRender<Cmd>>(stop: &AtomicBool, rx: &Receiver<Cmd>, renderer: &mut R) -> bool {
        type NewFn = unsafe extern "C" fn(
            *const c_char,
            *const c_char,
            c_int,
            *const c_char,
            *const c_char,
            *const PaSampleSpec,
            *const c_void,
            *const PaBufferAttr,
            *mut c_int,
        ) -> *mut c_void;
        type WriteFn = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int;
        type FreeFn = unsafe extern "C" fn(*mut c_void);

        let Ok(lib) = (unsafe { libloading::Library::new("libpulse-simple.so.0") }) else {
            return false;
        };
        let Ok(pa_new) = (unsafe { lib.get::<NewFn>(b"pa_simple_new\0") }) else { return false };
        let Ok(pa_write) = (unsafe { lib.get::<WriteFn>(b"pa_simple_write\0") }) else { return false };
        let Ok(pa_free) = (unsafe { lib.get::<FreeFn>(b"pa_simple_free\0") }) else { return false };

        let name = c"First Principles";
        let stream = c"game";
        let spec = PaSampleSpec { format: PA_SAMPLE_S16LE, rate: SAMPLE_RATE as u32, channels: 2 };
        // Without a target length the server buffers about two seconds, and every sound comes that
        // late. Four of our buffers (about 43 ms) keeps it responsive.
        let attr = PaBufferAttr { maxlength: u32::MAX, tlength: (FRAMES_PER_BUFFER * 4 * 4) as u32, prebuf: u32::MAX, minreq: u32::MAX, fragsize: u32::MAX };
        let connect = || {
            let mut err: c_int = 0;
            let handle = unsafe {
                pa_new(std::ptr::null(), name.as_ptr(), PA_STREAM_PLAYBACK, std::ptr::null(), stream.as_ptr(), &spec, std::ptr::null(), &attr, &mut err)
            };
            (!handle.is_null()).then_some(handle)
        };
        let Some(mut handle) = connect() else { return false };

        let mut buf = vec![0i16; FRAMES_PER_BUFFER * 2];
        let mut err: c_int = 0;
        while !stop.load(Ordering::Relaxed) {
            while let Ok(cmd) = rx.try_recv() {
                renderer.handle(cmd);
            }
            renderer.render(&mut buf);
            if unsafe { pa_write(handle, buf.as_ptr().cast::<c_void>(), buf.len() * 2, &mut err) } < 0 {
                // The server went away (a restart, or the output device changed): reconnect, taking
                // commands meanwhile so the game's state is current when the sound comes back.
                unsafe { pa_free(handle) };
                loop {
                    if stop.load(Ordering::Relaxed) {
                        return true;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    while let Ok(cmd) = rx.try_recv() {
                        renderer.handle(cmd);
                    }
                    if let Some(again) = connect() {
                        handle = again;
                        break;
                    }
                }
            }
        }
        unsafe { pa_free(handle) };
        true
    }

    fn try_alsa<Cmd, R: AudioRender<Cmd>>(stop: &AtomicBool, rx: &Receiver<Cmd>, renderer: &mut R) -> bool {
        type OpenFn = unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int;
        type ParamsFn = unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;
        type WriteFn = unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> isize;
        type RecoverFn = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int;
        type CloseFn = unsafe extern "C" fn(*mut c_void) -> c_int;

        let Ok(lib) = (unsafe { libloading::Library::new("libasound.so.2") }) else {
            return false;
        };
        let Ok(open) = (unsafe { lib.get::<OpenFn>(b"snd_pcm_open\0") }) else { return false };
        let Ok(set_params) = (unsafe { lib.get::<ParamsFn>(b"snd_pcm_set_params\0") }) else { return false };
        let Ok(writei) = (unsafe { lib.get::<WriteFn>(b"snd_pcm_writei\0") }) else { return false };
        let Ok(recover) = (unsafe { lib.get::<RecoverFn>(b"snd_pcm_recover\0") }) else { return false };
        let Ok(close) = (unsafe { lib.get::<CloseFn>(b"snd_pcm_close\0") }) else { return false };

        let dev = CStr::from_bytes_with_nul(b"default\0").expect("valid cstr");
        let mut pcm: *mut c_void = std::ptr::null_mut();
        if unsafe { open(&mut pcm, dev.as_ptr(), 0, 0) } < 0 || pcm.is_null() {
            return false;
        }
        // SND_PCM_FORMAT_S16_LE = 2, SND_PCM_ACCESS_RW_INTERLEAVED = 3.
        if unsafe { set_params(pcm, 2, 3, 2, SAMPLE_RATE as u32, 1, 50_000) } < 0 {
            unsafe { close(pcm) };
            return false;
        }

        let mut buf = vec![0i16; FRAMES_PER_BUFFER * 2];
        while !stop.load(Ordering::Relaxed) {
            while let Ok(cmd) = rx.try_recv() {
                renderer.handle(cmd);
            }
            renderer.render(&mut buf);
            let mut offset = 0usize;
            while offset < FRAMES_PER_BUFFER && !stop.load(Ordering::Relaxed) {
                let n = unsafe { writei(pcm, buf[offset * 2..].as_ptr().cast::<c_void>(), FRAMES_PER_BUFFER - offset) };
                if n < 0 {
                    if unsafe { recover(pcm, n as c_int, 1) } < 0 {
                        // The device is gone: fall back to the silent loop, which keeps taking commands.
                        unsafe { close(pcm) };
                        return false;
                    }
                } else {
                    offset += n as usize;
                }
            }
        }
        unsafe { close(pcm) };
        true
    }
}

#[cfg(target_os = "macos")]
mod macos_audio {
    use super::{AudioRender, FRAMES_PER_BUFFER};
    use crate::audio::synth::SAMPLE_RATE;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::Receiver;
    use std::time::Duration;

    const NUM_BUFFERS: usize = 4;
    const K_AUDIO_FORMAT_LINEAR_PCM: u32 = 0x6C70_636D; // 'lpcm'
    const K_LINEAR_PCM_FORMAT_FLAG_IS_SIGNED_INTEGER: u32 = 1 << 2;
    const K_LINEAR_PCM_FORMAT_FLAG_IS_PACKED: u32 = 1 << 3;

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

    #[repr(C)]
    struct AudioQueueBuffer {
        audio_data_bytes_capacity: u32,
        audio_data: *mut c_void,
        audio_data_byte_size: u32,
        user_data: *mut c_void,
        packet_description_capacity: u32,
        packet_descriptions: *mut c_void,
        packet_description_count: u32,
    }

    struct CallbackState {
        done: [AtomicBool; NUM_BUFFERS],
    }

    #[link(name = "AudioToolbox", kind = "framework")]
    unsafe extern "C" {
        fn AudioQueueNewOutput(
            format: *const AudioStreamBasicDescription,
            callback: extern "C" fn(*mut c_void, *mut c_void, *mut AudioQueueBuffer),
            user_data: *mut c_void,
            run_loop: *mut c_void,
            run_loop_mode: *const c_void,
            flags: u32,
            out_aq: *mut *mut c_void,
        ) -> i32;
        fn AudioQueueAllocateBuffer(aq: *mut c_void, byte_size: u32, out_buf: *mut *mut AudioQueueBuffer) -> i32;
        fn AudioQueueEnqueueBuffer(aq: *mut c_void, buf: *mut AudioQueueBuffer, num_packet_descs: u32, packet_descs: *const c_void) -> i32;
        fn AudioQueueStart(aq: *mut c_void, start_time: *const c_void) -> i32;
        fn AudioQueueDispose(aq: *mut c_void, immediate: u8) -> i32;
    }

    extern "C" fn on_buffer(user_data: *mut c_void, _aq: *mut c_void, buf: *mut AudioQueueBuffer) {
        if user_data.is_null() || buf.is_null() {
            return;
        }
        // SAFETY: `user_data` points to `CallbackState` alive for the entire `AudioQueue` lifetime.
        let state = unsafe { &*(user_data as *const CallbackState) };
        let idx = unsafe { (*buf).user_data as usize };
        if let Some(flag) = state.done.get(idx) {
            flag.store(true, Ordering::Release);
        }
    }

    pub fn run<Cmd, R: AudioRender<Cmd>>(stop: &AtomicBool, rx: &Receiver<Cmd>, renderer: &mut R) -> bool {
        let fmt = AudioStreamBasicDescription {
            sample_rate: SAMPLE_RATE as f64,
            format_id: K_AUDIO_FORMAT_LINEAR_PCM,
            format_flags: K_LINEAR_PCM_FORMAT_FLAG_IS_SIGNED_INTEGER | K_LINEAR_PCM_FORMAT_FLAG_IS_PACKED,
            bytes_per_packet: 4,
            frames_per_packet: 1,
            bytes_per_frame: 4,
            channels_per_frame: 2,
            bits_per_channel: 16,
            reserved: 0,
        };
        let state = Box::new(CallbackState { done: std::array::from_fn(|_| AtomicBool::new(false)) });
        let state_ptr = (&*state as *const CallbackState).cast_mut().cast::<c_void>();
        let mut aq: *mut c_void = std::ptr::null_mut();
        if unsafe { AudioQueueNewOutput(&fmt, on_buffer, state_ptr, std::ptr::null_mut(), std::ptr::null(), 0, &mut aq) } != 0 || aq.is_null() {
            return false;
        }
        let byte_size = (FRAMES_PER_BUFFER * 2 * size_of::<i16>()) as u32;
        let mut bufs: Vec<*mut AudioQueueBuffer> = Vec::with_capacity(NUM_BUFFERS);
        let mut pcm = vec![0i16; FRAMES_PER_BUFFER * 2];
        for i in 0..NUM_BUFFERS {
            let mut ptr: *mut AudioQueueBuffer = std::ptr::null_mut();
            if unsafe { AudioQueueAllocateBuffer(aq, byte_size, &mut ptr) } != 0 || ptr.is_null() {
                unsafe { AudioQueueDispose(aq, 1) };
                return false;
            }
            while let Ok(cmd) = rx.try_recv() {
                renderer.handle(cmd);
            }
            renderer.render(&mut pcm);
            unsafe {
                (*ptr).user_data = i as *mut c_void;
                (*ptr).audio_data_byte_size = byte_size;
                std::ptr::copy_nonoverlapping(pcm.as_ptr(), (*ptr).audio_data.cast::<i16>(), pcm.len());
                AudioQueueEnqueueBuffer(aq, ptr, 0, std::ptr::null());
            }
            bufs.push(ptr);
        }
        if unsafe { AudioQueueStart(aq, std::ptr::null()) } != 0 {
            unsafe { AudioQueueDispose(aq, 1) };
            return false;
        }
        let mut idx = 0usize;
        while !stop.load(Ordering::Relaxed) {
            if !state.done[idx].swap(false, Ordering::Acquire) {
                std::thread::sleep(Duration::from_millis(2));
                continue;
            }
            while let Ok(cmd) = rx.try_recv() {
                renderer.handle(cmd);
            }
            renderer.render(&mut pcm);
            let ptr = bufs[idx];
            unsafe {
                (*ptr).audio_data_byte_size = byte_size;
                std::ptr::copy_nonoverlapping(pcm.as_ptr(), (*ptr).audio_data.cast::<i16>(), pcm.len());
                AudioQueueEnqueueBuffer(aq, ptr, 0, std::ptr::null());
            }
            idx = (idx + 1) % NUM_BUFFERS;
        }
        unsafe { AudioQueueDispose(aq, 1) };
        drop(state);
        true
    }
}
