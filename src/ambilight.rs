use std::cell::Cell;
use std::io::Write;
use std::net::UdpSocket;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchRetained};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_core_graphics::CGMainDisplayID;
use objc2_core_media::{CMSampleBuffer, CMTime, CMTimeFlags};
use objc2_core_video::{
    CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow, CVPixelBufferGetHeight,
    CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress,
};
use objc2_foundation::{NSArray, NSError, NSObject, NSObjectProtocol};
use objc2_screen_capture_kit::{
    SCContentFilter, SCShareableContent, SCStream, SCStreamConfiguration, SCStreamOutput,
    SCStreamOutputType,
};

const GRID_W: usize = 32;
const FPS: i64 = 10;
const ALPHA: f32 = 0.4;
const MIN_DELTA: i16 = 3;
const BGRA: u32 = 0x4247_5241;

static RUNNING: AtomicBool = AtomicBool::new(false);
static STREAM: Mutex<Option<Held>> = Mutex::new(None);

struct Held {
    stream: Retained<SCStream>,
    _sink: Retained<FrameSink>,
    _queue: DispatchRetained<DispatchQueue>,
}

unsafe impl Send for Held {}

struct SinkIvars {
    socket: UdpSocket,
    smooth: Cell<[f32; 3]>,
    last: Cell<[u8; 3]>,
    primed: Cell<bool>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = SinkIvars]
    struct FrameSink;

    unsafe impl NSObjectProtocol for FrameSink {}

    unsafe impl SCStreamOutput for FrameSink {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn did_output(&self, _s: &SCStream, sample: &CMSampleBuffer, kind: SCStreamOutputType) {
            if kind != SCStreamOutputType::Screen {
                return;
            }
            if let Some(avg) = average_color(sample) {
                self.push(avg);
            }
        }
    }
);

impl FrameSink {
    fn push(&self, rgb: [f32; 3]) {
        let iv = self.ivars();
        let mut s = iv.smooth.get();

        if !iv.primed.get() {
            s = rgb;
            iv.primed.set(true);
        }

        for i in 0..3 {
            s[i] += (rgb[i] - s[i]) * ALPHA;
        }
        iv.smooth.set(s);

        let next = [s[0].round() as u8, s[1].round() as u8, s[2].round() as u8];
        let last = iv.last.get();
        if next
            .iter()
            .zip(last)
            .all(|(a, b)| (*a as i16 - b as i16).abs() < MIN_DELTA)
        {
            return;
        }
        iv.last.set(next);

        let mut buf = [0u8; 128];
        let mut cur: &mut [u8] = &mut buf;
        let _ = write!(
            cur,
            r#"{{"msg":{{"cmd":"colorwc","data":{{"color":{{"r":{},"g":{},"b":{}}},"colorTemInKelvin":0}}}}}}"#,
            next[0], next[1], next[2]
        );

        let n = 128 - cur.len();
        let _ = iv.socket.send(&buf[..n]);
    }
}

fn average_color(sample: &CMSampleBuffer) -> Option<[f32; 3]> {
    unsafe {
        let pb = sample.image_buffer()?;
        if CVPixelBufferLockBaseAddress(&pb, CVPixelBufferLockFlags::ReadOnly) != 0 {
            return None;
        }

        let base = CVPixelBufferGetBaseAddress(&pb) as *const u8;
        let stride = CVPixelBufferGetBytesPerRow(&pb);
        let (w, h) = (CVPixelBufferGetWidth(&pb), CVPixelBufferGetHeight(&pb));

        let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
        if !base.is_null() {
            for y in 0..h {
                let row = std::slice::from_raw_parts(base.add(y * stride), w * 4);
                for px in row.chunks_exact(4) {
                    b += px[0] as u32;
                    g += px[1] as u32;
                    r += px[2] as u32;
                }
            }
        }

        CVPixelBufferUnlockBaseAddress(&pb, CVPixelBufferLockFlags::ReadOnly);

        let n = (w * h).max(1) as f32;
        Some([r as f32 / n, g as f32 / n, b as f32 / n])
    }
}

unsafe fn build(ip: &str, content: *mut SCShareableContent) -> Result<Held, String> {
    unsafe {
        let content = content.as_ref().ok_or("No shareable content")?;

        let main = CGMainDisplayID();
        let displays = content.displays();
        let display = displays
            .iter()
            .find(|d| d.displayID() == main)
            .or_else(|| displays.firstObject())
            .ok_or("no display found")?;

        let (dw, dh) = (display.width() as usize, display.height() as usize);
        let th = (GRID_W * dh / dw.max(1)).max(1);

        let filter = SCContentFilter::initWithDisplay_excludingWindows(
            SCContentFilter::alloc(),
            &display,
            &NSArray::new(),
        );

        let cfg = SCStreamConfiguration::new();
        cfg.setWidth(GRID_W);
        cfg.setHeight(th);
        cfg.setPixelFormat(BGRA);
        cfg.setQueueDepth(3);
        cfg.setShowsCursor(false);
        cfg.setMinimumFrameInterval(CMTime {
            value: 1,
            timescale: FPS as i32,
            flags: CMTimeFlags::Valid,
            epoch: 0,
        });

        let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
        socket.connect((ip, 4003)).map_err(|e| e.to_string())?;

        let sink = FrameSink::alloc().set_ivars(SinkIvars {
            socket,
            smooth: Cell::new([0.0; 3]),
            last: Cell::new([0; 3]),
            primed: Cell::new(false),
        });
        let sink: Retained<FrameSink> = msg_send![super(sink), init];

        let stream =
            SCStream::initWithFilter_configuration_delegate(SCStream::alloc(), &filter, &cfg, None);
        let queue = DispatchQueue::new("govee.ambilight", None);

        stream
            .addStreamOutput_type_sampleHandlerQueue_error(
                ProtocolObject::from_ref(&*sink),
                SCStreamOutputType::Screen,
                Some(&queue),
            )
            .map_err(|e| e.localizedDescription().to_string())?;

        stream.startCaptureWithCompletionHandler(Some(&RcBlock::new(|err: *mut NSError| {
            if let Some(e) = err.as_ref() {
                eprintln!("ambilight start failed: {}", e.localizedDescription());
            }
        })));

        Ok(Held {
            stream,
            _sink: sink,
            _queue: queue,
        })
    }
}

pub fn start(ip: String) {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }

    let handler = RcBlock::new(
        move |content: *mut SCShareableContent, _err: *mut NSError| match unsafe {
            build(&ip, content)
        } {
            Ok(held) => {
                if RUNNING.load(Ordering::SeqCst) {
                    *STREAM.lock().unwrap() = Some(held);
                } else {
                    unsafe { held.stream.stopCaptureWithCompletionHandler(None) };
                }
            }
            Err(e) => {
                eprintln!("Ambilight: {e}");
                RUNNING.store(false, Ordering::SeqCst);
            }
        },
    );
    unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&handler) };
}

pub fn stop() {
    RUNNING.store(false, Ordering::SeqCst);
    if let Some(h) = STREAM.lock().unwrap().take() {
        unsafe { h.stream.stopCaptureWithCompletionHandler(None) };
    }
}

pub fn is_running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}
