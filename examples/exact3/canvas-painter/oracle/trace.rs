// Extra observation pass in scratch only. The uninstrumented test pass
// runs separately. Input records are length-prefixed to preserve seals.
mod cp_trace {
    use super::*;
    use std::io::Write;
    fn stream() -> std::fs::File {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::var_os("CP_TRACE").unwrap())
            .unwrap()
    }
    pub fn init(size: [u32; 2]) {
        writeln!(
            stream(),
            "N {} {} {}",
            size[0],
            size[1],
            std::thread::current().name().unwrap_or("-")
        )
        .unwrap();
    }
    fn word(hash: &mut u64, x: u32) {
        *hash = (*hash ^ x as u64).wrapping_mul(1099511628211)
    }
    fn bits(x: f32) -> u32 {
        if x.is_nan() { 0xffc00000 } else { x.to_bits() }
    }
    pub fn add(source: &str, image: &Image) {
        let mut hash = 0;
        for c in &image.pixels {
            word(&mut hash, u32::from_le_bytes(*c))
        }
        writeln!(
            stream(),
            "I {source:?} {} {} {} {hash}",
            image.width,
            image.height,
            image.pixels.len()
        )
        .unwrap();
    }
    pub fn added(answer: &Result<(), CanvasError>) {
        writeln!(stream(), "A {answer:?}").unwrap();
    }
    pub fn trace(lists: &[&[u8]], retained: usize, answer: &Result<PaintList, CanvasError>) {
        let mut file = stream();
        writeln!(file, "C {retained} {}", lists.len()).unwrap();
        for list in lists {
            file.write_all(&(list.len() as u32).to_le_bytes()).unwrap();
            file.write_all(list).unwrap();
        }
        let list = match answer {
            Ok(l) => l,
            Err(e) => {
                writeln!(file, "E {e:?}").unwrap();
                return;
            }
        };
        let h = signature(list);
        writeln!(file, "P {} {h}", list.0.len()).unwrap();
    }
    pub fn signature(list: &PaintList) -> u64 {
        let mut h = 0;
        for cmd in &list.0 {
            let (path, rule, ink) = match cmd {
                PainterCommand::Save => {
                    word(&mut h, 1);
                    continue;
                }
                PainterCommand::Restore => {
                    word(&mut h, 2);
                    continue;
                }
                PainterCommand::Clip {
                    path,
                    rule,
                    transform,
                } => {
                    word(&mut h, 3);
                    for v in transform.0 {
                        word(&mut h, bits(v))
                    }
                    (path, *rule, None)
                }
                PainterCommand::Draw {
                    path,
                    ink,
                    rule,
                    op,
                } => {
                    word(&mut h, 4);
                    word(&mut h, *op as u32);
                    (path.as_ref(), *rule, Some(ink))
                }
                PainterCommand::Blurred {
                    path,
                    ink,
                    rule,
                    sigma,
                } => {
                    word(&mut h, 5);
                    word(&mut h, bits(*sigma));
                    (path.as_ref(), *rule, Some(ink))
                }
                _ => unreachable!(),
            };
            word(&mut h, rule as u32);
            word(&mut h, path.verbs().len() as u32);
            for v in path.verbs() {
                let (tag, [x, y]) = match *v {
                    PathVerb::Move(p) => (0, p),
                    PathVerb::Line(p) => (1, p),
                    PathVerb::Close => (5, [0., 0.]),
                    _ => unreachable!(),
                };
                word(&mut h, tag);
                word(&mut h, bits(x));
                word(&mut h, bits(y));
            }
            match ink {
                None => {}
                Some(Ink::Floored(c)) => {
                    word(&mut h, 6);
                    word(&mut h, u32::from_le_bytes(*c))
                }
                Some(Ink::Solid(c)) => {
                    word(&mut h, 7);
                    for v in c {
                        word(&mut h, bits(*v))
                    }
                }
                Some(Ink::Shaded(shader)) => {
                    word(&mut h, 8);
                    for (x, y) in [
                        (0, 0),
                        (1, 1),
                        (2, 0),
                        (3, 2),
                        (3, 3),
                        (9, 7),
                        (13, 49),
                        (15, 3),
                    ] {
                        for v in shader.sample(x, y) {
                            word(&mut h, bits(v))
                        }
                    }
                }
            }
        }
        h
    }
}
