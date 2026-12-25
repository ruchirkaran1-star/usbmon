use android_activity::{AndroidApp, MainEvent, PollEvent, WindowManagerFlags as F};
use ndk::media::media_codec::{
    DequeuedInputBufferResult as In, DequeuedOutputBufferInfoResult as Out,
    MediaCodec, MediaCodecDirection,
};
use ndk::{media::media_format::MediaFormat, native_window::NativeWindow};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{mpsc, Arc, Mutex};
use std::{error::Error, thread, time::Duration};

type Shared = Arc<Mutex<Option<NativeWindow>>>;

#[no_mangle]
fn android_main(app: AndroidApp) {
    app.set_window_flags(F::FULLSCREEN | F::KEEP_SCREEN_ON | F::LAYOUT_NO_LIMITS, F::empty());
    let window: Shared = Default::default();
    let w2 = window.clone();
    thread::spawn(move || {
        let server = TcpListener::bind("0.0.0.0:5000").expect("port 5000");
        for sock in server.incoming().flatten() {
            let _ = serve(sock, &w2);
        }
    });
    let mut quit = false;
    while !quit {
        app.poll_events(Some(Duration::from_millis(200)), |e| {
            if let PollEvent::Main(e) = e {
                match e {
                    MainEvent::InitWindow { .. } => *window.lock().unwrap() = app.native_window(),
                    MainEvent::TerminateWindow { .. } => *window.lock().unwrap() = None,
                    MainEvent::Destroy => quit = true,
                    _ => {}
                }
            }
        });
    }
}

fn serve(mut sock: TcpStream, shared: &Shared) -> Result<(), Box<dyn Error>> {
    let win = shared.lock().unwrap().clone().ok_or("no window")?;
    let (w, h) = (win.width(), win.height());
    sock.set_nodelay(true)?;
    sock.write_all(&w.to_be_bytes())?;
    sock.write_all(&h.to_be_bytes())?;
    let mut c = [0u8; 1];
    sock.read_exact(&mut c)?;
    let mime = if c[0] == 5 { "video/hevc" } else { "video/avc" };

    let codec = MediaCodec::from_decoder_type(mime).ok_or("no decoder")?;
    let mut f = MediaFormat::new();
    f.set_str("mime", mime);
    f.set_i32("width", w);
    f.set_i32("height", h);
    f.set_i32("low-latency", 1);
    f.set_i32("priority", 0);
    codec.configure(&f, Some(&win), MediaCodecDirection::Decoder)?;
    codec.start()?;

    let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(1);
    thread::spawn(move || loop {
        let mut n = [0u8; 4];
        if sock.read_exact(&mut n).is_err() { break; }
        let n = u32::from_be_bytes(n) as usize;
        if n > 16 << 20 { break; }
        let mut data = vec![0; n];
        if sock.read_exact(&mut data).is_err() || tx.send(data).is_err() { break; }
    });

    let mut pending: Option<Vec<u8>> = None;
    let mut pts = 0u64;
    while shared.lock().unwrap().is_some() {
        if pending.is_none() {
            match rx.recv_timeout(Duration::from_millis(1)) {
                Ok(d) => pending = Some(d),
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(_) => {}
            }
        }
        if let Some(data) = &pending {
            if let In::Buffer(mut buf) = codec.dequeue_input_buffer(Duration::from_millis(1))? {
                let dst = buf.buffer_mut();
                if data.len() > dst.len() { return Err("frame too large".into()); }
                for (d, s) in dst.iter_mut().zip(data) { d.write(*s); }
                pts += 16_666;
                codec.queue_input_buffer(buf, 0, data.len(), pts, 0)?;
                pending = None;
            }
        }
        while let Out::Buffer(out) = codec.dequeue_output_buffer(Duration::from_millis(1))? {
            codec.release_output_buffer(out, true)?;
        }
    }
    codec.stop()?;
    Ok(())
}
