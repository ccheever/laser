#![allow(dead_code)]
use std::{cell::Cell, collections::BTreeMap};
include!("original.rs");
const SOURCE_SHADER_REFUSAL: &str = "source";
struct Refusal {
    command_index: u32,
    reason: String,
}
struct Capabilities(bool);
impl Capabilities {
    const TRANSIENT_ATTACHMENTS: u32 = 8;
    const BASE_INSTANCE: u32 = 1024;
    fn contains(&self, n: u32) -> bool {
        n == 1024 && self.0
    }
}
struct TextureUsage(bool);
impl TextureUsage {
    const TRANSIENT: u32 = 16;
    fn contains(&self, _: u32) -> bool {
        self.0
    }
}
struct D {
    size: u64,
}
struct Size {
    width: u32,
    height: u32,
}
struct Desc {
    size: Size,
    layers: u32,
    usage: TextureUsage,
}
struct Handle {
    index: u32,
}
struct Pipe {
    targets: Vec<()>,
}
struct Pass {
    colors: Vec<()>,
    depth: Option<()>,
    pass: u32,
}
struct Entry {
    resource: BindingResource,
}
enum BindingResource {
    Buffer((), u64, ()),
}
struct Span {
    length: u32,
}
enum PresentTarget {
    Surface { surface: u32, texture: u32 },
    Other,
}
enum Command {
    CreateTexture(Handle, Desc),
    CreateMipTexture(Handle, Desc, u32),
    CreateBuffer((), D),
    CreateTextureView(()),
    CreateTextureViewMip {},
    CreateComputePipeline(()),
    CreateSampler(()),
    CreateAnisotropicSampler(()),
    CreateBakedShaderModule(()),
    CreateBindGroup((), (), Vec<Entry>),
    CreateRenderPipeline((), Pipe),
    CreateShaderModule(()),
    Draw((), std::ops::Range<u32>),
    DrawIndexed((), (), std::ops::Range<u32>),
    BeginRenderPass(Pass),
    BeginComputePass(Pass),
    ReadBuffer { size: u64 },
    WriteBuffer { bytes: Span },
    WriteTexture(()),
    WriteTextureMip(()),
    ReadTexture {},
    CopyTexture {},
    Present { target: PresentTarget },
    Destroy(()),
    Other,
}
struct Frame {
    commands: Vec<Command>,
}
struct Feedback(bool);
impl Feedback {
    fn has_pending(&self) -> bool {
        self.0
    }
}
struct Device {
    lost: bool,
    serial: u64,
    flight: Vec<()>,
    retired: Vec<()>,
    replies: Vec<()>,
    feedback: Feedback,
    next_poll: Cell<Option<u64>>,
    max_buffer: u64,
    max_dimension: u32,
    layers: Vec<()>,
    timestamps: Option<()>,
    base: bool,
}
impl Device {
    fn capabilities(&self) -> Capabilities {
        Capabilities(self.base)
    }
    fn check_present_texture(
        &self,
        _: u32,
        _: u32,
        _: &BTreeMap<u32, &Desc>,
    ) -> Result<(), String> {
        Ok(())
    }
}
mod validate {
    pub fn texture_descriptor(_: &super::Desc, _: u32) -> Result<(), String> {
        Ok(())
    }
}
mod ffi {
    use std::cell::Cell;
    thread_local! {pub static NOW:Cell<u64>=Cell::new(0);pub static READ:Cell<bool>=Cell::new(false);}
    pub fn host_time_ns() -> u64 {
        READ.set(true);
        NOW.get()
    }
}
fn main() {
    let mut d = Device {
        lost: false,
        serial: 0,
        flight: vec![],
        retired: vec![],
        replies: vec![],
        feedback: Feedback(false),
        next_poll: Cell::new(None),
        max_buffer: 256,
        max_dimension: 32,
        layers: vec![],
        timestamps: None,
        base: false,
    };
    for lost in [true, false] {
        for depth in 0..5 {
            for prev in [0, 1, u64::MAX - 1, u64::MAX] {
                d.lost = lost;
                d.flight = vec![(); depth];
                d.serial = prev;
                let (code, n) = match d.serial() {
                    Ok(n) => (0, n),
                    Err(r) if r.starts_with("device lost") => (1, 0),
                    Err(r) if r.starts_with("completion held") => (2, 0),
                    Err(r) if r == "completion serial exhausted" => (3, 0),
                    Err(e) => panic!("{e}"),
                };
                println!(
                    "gm_test_serial(lost: {lost}, depth: {depth}, prev: {prev}, code: {code}, n: {n})"
                );
            }
        }
    }
    for mask in 0..32 {
        let (f, t, r, b, armed) = (
            mask & 1 > 0,
            mask & 2 > 0,
            mask & 4 > 0,
            mask & 8 > 0,
            mask & 16 > 0,
        );
        d.flight = vec![(); f as usize];
        d.retired = vec![(); t as usize];
        d.replies = vec![(); r as usize];
        d.feedback = Feedback(b);
        for now in [
            0,
            7,
            u64::MAX - 4000001,
            u64::MAX - 4000000,
            u64::MAX - 3999999,
            u64::MAX,
        ] {
            d.next_poll.set(armed.then_some(77));
            ffi::NOW.set(now);
            ffi::READ.set(false);
            let due = d.poll_deadline();
            let read = ffi::READ.get();
            println!(
                "gm_test_deadline(f: {f}, t: {t}, r: {r}, b: {b}, armed: {armed}, now: {now}, read: {read}, valid: {}, due: {})",
                due.is_some(),
                due.unwrap_or(0)
            );
        }
    }
    use Command::*;
    let present = || Present {
        target: PresentTarget::Surface {
            surface: 1,
            texture: 2,
        },
    };
    for op in 0..=14 {
        for flag in [true, false] {
            d.base = flag;
            d.timestamps = flag.then_some(());
            for (a, b, c) in [
                (0, 0, 0),
                (1, 2, 0),
                (8, 1, 1),
                (9, 1, 2),
                (32, 32, 2048),
                (32, 33, 2048),
                (33, 32, 2048),
                (32, 32, 2049),
                (255, 0, 0),
                (256, 0, 0),
                (257, 0, 0),
            ] {
                if op == 2 || (b <= 2 && c <= 2) {
                    let p = || Pass {
                        pass: 19,
                        colors: vec![(); a as usize],
                        depth: flag.then_some(()),
                    };
                    let cmd = match op {
                        1 => CreateBuffer((), D { size: a }),
                        2 => CreateTexture(
                            Handle { index: 3 },
                            Desc {
                                size: Size {
                                    width: a as u32,
                                    height: b,
                                },
                                layers: c,
                                usage: TextureUsage(flag),
                            },
                        ),
                        3 => CreateSampler(()),
                        4 => CreateBindGroup(
                            (),
                            (),
                            vec![Entry {
                                resource: BindingResource::Buffer((), a, ()),
                            }],
                        ),
                        5 => CreateRenderPipeline(
                            (),
                            Pipe {
                                targets: vec![(); a as usize],
                            },
                        ),
                        6 => CreateShaderModule(()),
                        7 => Draw((), a as u32..400),
                        8 => BeginRenderPass(p()),
                        9 => BeginComputePass(p()),
                        10 => ReadBuffer { size: a },
                        11 => WriteBuffer {
                            bytes: Span { length: a as u32 },
                        },
                        12 => ReadTexture {},
                        13 => present(),
                        14 => Destroy(()),
                        _ => Other,
                    };
                    let commands = vec![if op == 13 && flag { present() } else { Other }, cmd];
                    let (reason, summary, last, pass) = match d.preflight(&Frame { commands }) {
                        Ok(s) => (
                            0,
                            (s.has_create as u32)
                                + 2 * (s.has_gpu_work as u32)
                                + 4 * (s.has_pipeline as u32)
                                + 8 * (s.has_destroy as u32),
                            s.last_present.map_or(0, |i| i + 1),
                            s.pass_count,
                        ),
                        Err(e) => {
                            assert_eq!(e.command_index, 1);
                            let k = [
                                "Metal buffer limit",
                                "Metal texture limit",
                                "Metal buffer binding",
                                "Metal pipeline target",
                                "source",
                                "ungranted",
                                "Metal pass",
                                "Metal readback",
                                "surface presented",
                            ]
                            .iter()
                            .position(|p| e.reason.starts_with(*p))
                            .unwrap();
                            (k + 1, 0, 0, 0)
                        }
                    };
                    println!(
                        "gm_test_scan(op: {op}, a: {a}, b: {b}, c: {c}, flag: {flag}, reason: {reason}, summary: {summary}, last: {last}, pass: {pass})"
                    );
                }
            }
        }
    }
}
