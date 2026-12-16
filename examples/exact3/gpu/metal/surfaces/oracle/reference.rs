mod trace;
mod oracle {
    use std::{cell::Cell, rc::Rc};
    include!("original.rs");
    thread_local! {static MAIN:Cell<bool>=const{Cell::new(false)};}
    struct MainThreadMarker;
    impl MainThreadMarker {
        fn new() -> Option<Self> {
            MAIN.get().then_some(Self)
        }
    }
    struct Session {
        present: bool,
        on_console: bool,
        asleep: bool,
    }
    #[derive(Copy, Clone, PartialEq)]
    enum Format {
        Rgba8Unorm,
        Rgba8UnormSrgb,
        Bgra8Unorm,
        Bgra8UnormSrgb,
        Depth32Float,
        R8Unorm,
        Rgba16Float,
        Rg16Float,
    }
    struct Config {
        width: u32,
        height: u32,
        format: Format,
    }
    struct Desc {
        size: Config,
        format: Format,
    }
    struct Texture(usize, usize);
    impl Texture {
        fn width(&self) -> usize {
            self.0
        }
        fn height(&self) -> usize {
            self.1
        }
    }
    struct Layer(bool);
    impl Layer {
        fn pointer(&self) -> u32 {
            1
        }
        fn hosted(&self) -> bool {
            self.0
        }
    }
    enum NextDrawable {
        Paced(()),
        DisplayLink(Option<()>),
    }
    mod pacing {
        pub enum Paced {
            Link(Pacer),
        }
        pub struct Pacer {
            pub shared: Shared,
        }
        pub struct Shared;
        impl Shared {
            pub fn put_back(&self, _: (), _: bool) {}
        }
    }
    struct Surface {
        layers: std::collections::BTreeMap<u32, ()>,
        max_dimension: u32,
        config: Config,
        visible: bool,
        layer: Layer,
        conversion: Option<()>,
        mismatches: u8,
        pacing: pacing::Paced,
        source: NextDrawable,
    }
    impl Surface {
        fn held(&self, f: impl FnOnce(&mut Option<()>) -> Option<()>) -> Option<Option<()>> {
            Some(f(&mut None))
        }
        fn submitted(&mut self) {}
    }
    #[derive(Debug, PartialEq, Copy, Clone)]
    struct Identity {
        backend: u32,
        vendor: u32,
        device: u32,
    }
    struct HostLayer {
        adapter: Identity,
    }
    struct Device {
        adapter: Identity,
        thread: DeviceThread,
    }
    type SurfaceId = u32;
    pub fn run() {
        let adapter = Identity {
            backend: 7,
            vendor: u32::MAX,
            device: 0,
        };
        for main in [false, true] {
            MAIN.set(main);
            let released = HostLayer { adapter }.release().is_ok();
            println!("gm_surfaces_release({main})=={released}");
        }
        for mask in 0..32 {
            let session = mask & 1 != 0;
            let exclusive = mask & 2 != 0;
            let other = Identity {
                backend: 7 ^ (mask & 4),
                vendor: u32::MAX ^ (mask & 8),
                device: mask & 16,
            };
            let host = HostLayer { adapter: other };
            DEVICES.set(1);
            let mut d = Device {
                adapter,
                thread: DeviceThread { host: exclusive },
            };
            let result = if session {
                d.attach_host_layer(1, &host, [8, 8], false)
            } else {
                d.attach_view(1, &host, [8, 8], false)
            };
            let code = match result {
                Ok(()) => 0,
                Err(e) if e.starts_with("host layer needs") => 1,
                Err(e) if e.starts_with("host layer belongs") => 2,
                _ => unreachable!(),
            };
            println!(
                "gm_surfaces_host(session: {session}, exclusive: {exclusive}, backend: 7, vendor: 4294967295, device: 0, other_backend: {}, other_vendor: {}, other_device: {})=={code}",
                other.backend, other.vendor, other.device
            );
        }
        for mask in 0..8 {
            let (present, on_console, asleep) = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0);
            let a = match (Session {
                present,
                on_console,
                asleep,
            })
            .unseen()
            {
                None => 0,
                Some("no window server session") => 1,
                Some("the session is not on the console") => 2,
                Some("the display is asleep") => 3,
                _ => unreachable!(),
            };
            println!(
                "gm_surfaces_unseen(present: {present}, console: {on_console}, asleep: {asleep})=={a}"
            );
            for count in 0..3 {
                let (host, main, exclusive) = (present, on_console, asleep);
                DEVICES.set(count);
                EXCLUSIVE.set(exclusive);
                MAIN.set(main);
                let r = DeviceThread::claim(host);
                let code = match &r {
                    Ok(_) => 0,
                    Err(e) if e.starts_with("frame thread") => 1,
                    Err(_) => 2,
                };
                let (n, e) = (DEVICES.get(), EXCLUSIVE.get());
                drop(r);
                println!(
                    "gm_test_claim(count: {count}, exclusive: {exclusive}, host: {host}, main: {main}, code: {code}, n: {n}, e: {e}, left: {}, busy: {})",
                    DEVICES.get(),
                    EXCLUSIVE.get()
                );
            }
        }
        use Format::*;
        for hosted in [false, true] {
            let mut s = Surface {
                layers: Default::default(),
                max_dimension: 4,
                config: Config {
                    width: 4,
                    height: 3,
                    format: Bgra8Unorm,
                },
                visible: true,
                layer: Layer(hosted),
                conversion: None,
                mismatches: 0,
                pacing: pacing::Paced::Link(pacing::Pacer {
                    shared: pacing::Shared,
                }),
                source: NextDrawable::Paced(()),
            };
            s.max_dimension = 4096;
            let mut seed = 0x7ab001u32;
            for i in 0..64 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let (w, h) = match i / 8 {
                    0 => (0, 3),
                    1 => (4, 0),
                    2 => (4096, 4096),
                    3 => (4097, 1),
                    4 => (1, 4097),
                    5 => (8, 8),
                    _ => (seed % 5000, (seed >> 16) % 5000),
                };
                let format = [
                    Rgba8Unorm,
                    Rgba8UnormSrgb,
                    Bgra8Unorm,
                    Bgra8UnormSrgb,
                    Depth32Float,
                    R8Unorm,
                    Rgba16Float,
                    Rg16Float,
                ][i % 8];
                let exists = i >= 48 && i < 56;
                s.layers.clear();
                if exists {
                    s.layers.insert(7, ());
                }
                let code = match s.admit(
                    Config {
                        width: w,
                        height: h,
                        format,
                    },
                    Layer(hosted),
                    7,
                ) {
                    Ok(()) => 0,
                    Err(s) if s.starts_with("Metal layer already") => 1,
                    Err(s) if s.starts_with("invalid drawable") => 2,
                    Err(s) if s.starts_with("unsupported layer") => 3,
                    _ => unreachable!(),
                };
                println!(
                    "gm_test_attach(exists: {exists}, hosted: {hosted}, w: {w}, h: {h}, format: {}, code: {code})",
                    format as u32
                );
            }
            s.max_dimension = 4;
            for (w, h) in [
                (0, 0),
                (0, 3),
                (4, 0),
                (4, 3),
                (4, 4),
                (5, 1),
                (1, 5),
                (3, 2),
                (u32::MAX, 2),
            ] {
                s.config.width = w;
                s.config.height = h;
                s.visible = hosted;
                println!(
                    "gm_surfaces_visible(enabled: {hosted}, w: {w}, h: {h})=={}",
                    s.visible()
                );
                println!(
                    "gm_surfaces_extent(width: {w}, height: {h}, maximum: 4, hosted: {hosted})=={}",
                    s.check_extent(w, h, hosted).is_ok()
                );
            }
            for (width, height, w, h) in [
                (4, 3, 4, 3),
                (4, 3, 5, 3),
                (4, 3, 4, 4),
                (4, 3, 0, 1),
                (4, 3, 1, 0),
                (4, 3, 3, 2),
                (0, 3, 4, 3),
                (4, 0, 4, 3),
            ] {
                for (source, target) in [
                    (Rgba8Unorm, Bgra8Unorm),
                    (Rgba8UnormSrgb, Bgra8Unorm),
                    (Rgba8Unorm, Bgra8UnormSrgb),
                    (Bgra8Unorm, Bgra8Unorm),
                ] {
                    for conversion in [true, false] {
                        s.config = Config {
                            width,
                            height,
                            format: target,
                        };
                        s.conversion = conversion.then_some(());
                        let ok = s
                            .present(&Desc {
                                size: Config {
                                    width: w,
                                    height: h,
                                    format: source,
                                },
                                format: source,
                            })
                            .is_ok();
                        println!(
                            "gm_surfaces_present(w: {w}, h: {h}, width: {width}, height: {height}, source: {}, target: {}, hosted: {hosted}, conversion: {conversion})=={ok}",
                            source as u32, target as u32
                        );
                    }
                }
            }
            s.config = Config {
                width: 4,
                height: 3,
                format: Bgra8Unorm,
            };
            for (same, seeded, w, h) in [
                (true, false, 4, 3),
                (true, false, 5, 3),
                (true, false, 4, 4),
                (false, false, 4, 3),
                (false, true, 3, 2),
                (true, true, 5, 4),
            ] {
                for n in [0, 3, 4, 5, 254, 255] {
                    s.mismatches = n;
                    let a = match s.check(same as u32, Texture(w, h), seeded) {
                        Ok(Some(())) => 3,
                        Err(_) => 2,
                        Ok(None) if s.mismatches != n => 1,
                        _ => 0,
                    };
                    println!(
                        "gm_test_acquire(same: {same}, seeded: {seeded}, hosted: {hosted}, w: {w}, h: {h}, n: {n}, code: {a}, next: {})",
                        s.mismatches
                    );
                }
            }
        }
    }
}
fn main() {
    trace::run();
    oracle::run()
}
