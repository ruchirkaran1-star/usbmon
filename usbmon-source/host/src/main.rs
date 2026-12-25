// usage: usbmon-host <ip:port> [h264|h265] [va|x264|nv] [fps] [mbps] [WxH]
use anyhow::{Context, Result};
use gstreamer::{self as gst, prelude::*};
use gstreamer_app::AppSink;
use std::{collections::HashMap, io::{Read, Write}, net::TcpStream};
use zbus::{blocking::{Connection, Proxy}, zvariant::{OwnedObjectPath, Value}};

const DEST: &str = "org.gnome.Mutter.ScreenCast";

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: &str| a.get(i).cloned().unwrap_or(d.into());
    let (addr, codec, enc) = (arg(1, "127.0.0.1:5000"), arg(2, "h264"), arg(3, "va"));
    let fps: u32 = arg(4, "60").parse()?;
    anyhow::ensure!(fps >= 60, "fps must be 60 or more");
    anyhow::ensure!(codec == "h264" || codec == "h265", "codec must be h264 or h265");
    let kbps = arg(5, "30").parse::<u32>()? * 1000;

    // The tablet reports its own resolution
    let mut sock = TcpStream::connect(&addr).context("is the Android app open?")?;
    sock.set_nodelay(true)?;
    let mut hello = [0u8; 8];
    sock.read_exact(&mut hello).context("no reply from the app")?;
    let mut w = u32::from_be_bytes(hello[..4].try_into()?);
    let mut h = u32::from_be_bytes(hello[4..].try_into()?);
    if let Some(s) = a.get(6) {
        let (x, y) = s.split_once('x').context("size must be WxH")?;
        (w, h) = (x.parse()?, y.parse()?);
    }
    sock.write_all(&[if codec == "h265" { 5 } else { 4 }])?;

    // Virtual monitor (lives as long as this D-Bus connection)
    let bus = Connection::session()?;
    let root = Proxy::new(&bus, DEST, "/org/gnome/Mutter/ScreenCast", DEST)?;
    let sp: OwnedObjectPath = root.call("CreateSession", &(HashMap::<&str, Value>::new(),))?;
    let session = Proxy::new(&bus, DEST, sp, "org.gnome.Mutter.ScreenCast.Session")?;
    let props = HashMap::from([
        ("cursor-mode", Value::from(1u32)),
        ("is-platform", Value::from(true)),
    ]);
    let st: OwnedObjectPath = session.call("RecordVirtual", &(props,))?;
    let stream = Proxy::new(&bus, DEST, st, "org.gnome.Mutter.ScreenCast.Stream")?;
    let mut added = stream.receive_signal("PipeWireStreamAdded")?;
    session.call::<_, _, ()>("Start", &())?;
    let node: u32 = added.next().context("no PipeWire stream")?.body().deserialize()?;

    let gop = fps * 2;
    let encoder = match enc.as_str() {
        "va" => format!("vapostproc ! va{codec}enc rate-control=cbr bitrate={kbps} key-int-max={gop} b-frames=0 ref-frames=1 target-usage=6"),
        "nv" => format!("videoconvert ! nv{codec}enc zerolatency=true rc-mode=cbr bitrate={kbps} gop-size={gop}"),
        _ => {
            let x = if codec == "h265" { "x265enc" } else { "x264enc" };
            format!("videoconvert ! video/x-raw,format=I420 ! {x} tune=zerolatency speed-preset=ultrafast bitrate={kbps} key-int-max={gop}")
        }
    };
    gst::init()?;
    let desc = format!(
        "pipewiresrc path={node} do-timestamp=true always-copy=true keepalive-time=100 \
         ! video/x-raw,width={w},height={h},max-framerate={fps}/1 \
         ! queue max-size-buffers=1 max-size-bytes=0 max-size-time=0 leaky=downstream \
         ! {encoder} ! {codec}parse config-interval=-1 \
         ! video/x-{codec},stream-format=byte-stream,alignment=au \
         ! appsink name=sink sync=false max-buffers=1"
    );
    let pipe = gst::parse::launch(&desc)?.downcast::<gst::Pipeline>().unwrap();
    let sink = pipe.by_name("sink").unwrap().downcast::<AppSink>().unwrap();
    pipe.set_state(gst::State::Playing)?;
    println!("streaming {w}x{h}@{fps} {codec}");

    loop {
        let sample = sink.pull_sample().context("pipeline stopped (check encoder)")?;
        let map = sample.buffer().context("empty sample")?.map_readable()?;
        sock.write_all(&(map.len() as u32).to_be_bytes())?;
        sock.write_all(&map)?;
    }
}
