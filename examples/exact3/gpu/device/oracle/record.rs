use exact_gpu_device::*;
use std::io::Write;
include!(concat!(env!("S"), "/abi/device.rs"));

fn push(b: &mut Vec<u8>, n: u32) {
    b.extend(n.to_le_bytes());
}
fn blob(b: &mut Vec<u8>, v: &[u8]) {
    push(b, v.len() as u32);
    b.extend(v);
}
fn session(
    g: u32,
    adapter: Option<AdapterIdentity>,
    sid: u32,
    shown: bool,
    frames: Vec<(u64, Frame)>,
    out: &mut impl Write,
) {
    let mut device = Recorder::new(g, Capabilities(0));
    let mut w = vec![0; 65536];
    let mut buf = vec![0; 65536];
    assert!(ffi::gd_init(&mut w, g, 0).unwrap());
    assert!(ffi::gd_visible(&mut w, shown).unwrap());
    device.set_visible(shown);
    device.attach(SurfaceId(sid));
    assert!(ffi::gd_surface(&mut w, sid, true).unwrap());
    let mut b = [g, sid, shown as u32, adapter.is_some() as u32]
        .map(u32::to_le_bytes)
        .concat();
    if let Some(a) = adapter {
        assert!(ffi::gd_adapter(&mut w, a.backend, a.vendor, a.device).unwrap());
        for v in [a.backend, a.vendor, a.device] {
            push(&mut b, v)
        }
        device = device.with_adapter(a);
    }
    push(&mut b, frames.len() as u32);
    for (id, f) in frames {
        let v = encode(&f);
        device.submit(SubmissionId(id), &f);
        assert_eq!(ffi::gd_submit(&mut w, id, &v, false).unwrap(), 0);
        assert_eq!(w[48] as usize, device.frames().len());
        assert_eq!(w[49] != 0, device.has_replies());
        b.extend(id.to_le_bytes());
        blob(&mut b, &v);
        push(&mut b, w[48]);
    }
    for (i, f) in device.frames().iter().enumerate() {
        let v = encode(f);
        assert_eq!(ffi::gd_frame(&mut w, i as u32, &mut buf, false).unwrap(), 0);
        assert_eq!(&buf[..w[2] as usize], v);
        blob(&mut b, &v);
    }
    let pending = w[49];
    assert_eq!(ffi::gd_poll(&mut w, &mut buf[..5], false).unwrap(), 10);
    assert_eq!(pending, w[49]);
    for _ in 0..2 {
        let v = encode_replies(&device.poll());
        assert_eq!(ffi::gd_poll(&mut w, &mut buf, false).unwrap(), 0);
        assert_eq!(&buf[..w[2] as usize], v);
        blob(&mut b, &v);
    }
    out.write_all(&(b.len() as u32).to_le_bytes()).unwrap();
    out.write_all(&b).unwrap();
}
fn main() {
    let mut out = std::fs::File::create(concat!(env!("S"), "/sessions")).unwrap();
    let empty = Frame {
        commands: vec![],
        bytes: vec![],
    };
    session(
        4,
        None,
        0,
        true,
        vec![
            (19, empty.clone()),
            (
                3,
                Frame {
                    commands: vec![Command::EndRenderPass],
                    bytes: vec![],
                },
            ),
            (8, empty),
        ],
        &mut out,
    );
    let tex = Handle::new(0, 1);
    let present = Command::Present {
        target: PresentTarget::Surface {
            surface: SurfaceId(7),
            texture: tex,
        },
    };
    let mut picture = Frame {
        commands: vec![
            Command::CreateTexture(
                tex,
                TextureDesc {
                    size: Size {
                        width: 8,
                        height: 8,
                    },
                    format: Format::Bgra8Unorm,
                    usage: TextureUsage::RENDER_ATTACHMENT,
                    samples: SampleCount::One,
                    layers: 0,
                },
            ),
            present.clone(),
        ],
        bytes: vec![],
    };
    session(1, None, 7, true, vec![(1, picture.clone())], &mut out);
    picture.commands.push(present);
    session(
        1,
        None,
        7,
        false,
        vec![
            (1, picture.clone()),
            (2, picture.clone()),
            (
                3,
                Frame {
                    commands: picture.commands[1..].to_vec(),
                    bytes: vec![],
                },
            ),
        ],
        &mut out,
    );
    let hex = include_str!(concat!(env!("R"), "/../ring/tests/wire-bounds.hex"));
    for row in hex.lines() {
        let h = row.split_whitespace().nth(2).unwrap();
        let v: Vec<_> = (0..h.len())
            .step_by(2)
            .map(|p| u8::from_str_radix(&h[p..p + 2], 16).unwrap())
            .collect();
        let f = decode(&v).unwrap();
        let adapter = match f.picture() {
            Some(PresentTarget::CompletedImage(i)) => Some(i.adapter.clone()),
            _ => None,
        };
        for id in [0, 7, u64::MAX] {
            session(1, adapter.clone(), 0, true, vec![(id, f.clone())], &mut out);
        }
    }
    println!("{} recorder sessions", 3 + hex.lines().count() * 3);
}
