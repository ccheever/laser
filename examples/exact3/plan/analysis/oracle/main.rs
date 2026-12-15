use exact_plan::Value;
use exact_plan_analysis as a;
use std::io::Write;
struct Cases(std::fs::File);
impl Cases {
    fn new(name: &str) -> Self {
        Self(std::fs::File::create(format!("{name}.bin")).unwrap())
    }
    fn case(&mut self, op: u32, input: impl AsRef<[u8]>, expected: impl AsRef<[u8]>) {
        let (s, d) = (input.as_ref(), expected.as_ref());
        for v in [
            op,
            u32::try_from(s.len()).unwrap(),
            u32::try_from(d.len()).unwrap(),
        ] {
            self.0.write_all(&v.to_le_bytes()).unwrap()
        }
        self.0.write_all(s).unwrap();
        self.0.write_all(d).unwrap();
    }
}
fn value(x: Option<Value>) -> Vec<u8> {
    x.map(|v| v.to_bytes()).unwrap_or_default()
}
fn random() -> impl Iterator<Item = u32> {
    let mut x = 0x5eed1234u32;
    (0..64).map(move |_| {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        x
    })
}
fn page() {
    use a::page::*;
    let mut f = Cases::new("page");
    for b in (0..2048)
        .chain([
            1 << 16,
            3 << 16 | 1024,
            1 << 13,
            !0xC000,
            !0x8000,
            !0,
            16385,
            49152,
            2 << 16,
            2048,
            5120,
            6144,
            5120 | 5 << 16,
            32768,
        ])
        .chain(random())
    {
        let p = Page::from_bits(b);
        let wire = [
            p.hidden as u8,
            p.background.map_or(2, u8::from),
            p.on_line as u8,
            p.can_share as u8,
            p.can_share_files as u8,
            p.can_share_pictures as u8,
            p.can_open_files as u8,
            p.iframe_partition as u8,
            p.has_focus as u8,
            p.navigation,
            p.frozen as u8,
            p.persisted as u8,
            p.restores as u8,
            p.gpu_tier,
            (p.restores >> 8) as u8,
        ];
        f.case(0, b.to_le_bytes(), wire);
        f.case(1, wire, p.bits().to_le_bytes());
        f.case(2, b.to_le_bytes(), [p.in_background() as u8]);
        if [
            0,
            15,
            16,
            128,
            1024,
            8192,
            2048,
            5120,
            6144,
            131072,
            u32::MAX,
            64,
        ]
        .contains(&b)
        {
            for k in FIELDS.iter().copied().chain(["?"]) {
                f.case(
                    3,
                    [&b.to_le_bytes()[..], k.as_bytes()].concat(),
                    value(p.field(k)),
                );
            }
            f.case(4, b.to_le_bytes(), Value::str(p.gpu_tier()).to_bytes());
        }
    }
}
mod device;
fn put(b: &mut Vec<u8>, s: &str) {
    b.extend((u32::try_from(s.len()).unwrap()).to_le_bytes());
    b.extend(s.as_bytes())
}
mod delivery;
mod wire {
    include!("adapter/plan.rs");
}
pub(crate) mod scans;
pub(crate) mod values;
mod tool_wire {
    include!("adapter/tool_wire.rs");
}
mod reads;
mod surface;
mod tools;
fn main() {
    reads::harvest();
    surface::harvest();
    tools::harvest();
    values::harvest();
    scans::harvest();
    delivery::harvest();
    device::harvest();
    page();
    viewport();
}
fn viewport() {
    use a::viewport::*;
    use facts::*;
    let mut f = Cases::new("viewport");
    let v = Viewport::default();
    f.case(9, [], view(v));
    f.case(
        9,
        grid(1., 2., 1, 1, 0.)[..16].to_vec(),
        view(Viewport::sized(1., 2.)),
    );
    for b in (0..32)
        .chain([
            32, 64, 96, 128, 160, 192, 208, 256, 512, 768, 1024, 1280, 16384, 16400, 32768, 65536,
            !0,
        ])
        .chain((0..8).map(|i| i << 11))
        .chain(random())
    {
        let p = Preferences::from_bits(b);
        f.case(0, b.to_le_bytes(), pref(p));
        f.case(1, pref(p), p.bits().to_le_bytes());
        if b < 32 && b % 4 != 0 {
            continue;
        }
        let a = Viewport {
            preferences: p,
            ..v
        };
        for k in FIELDS.iter().copied().chain(["?"]) {
            if b > 65536 && b != !0 {
                break;
            }
            f.case(
                2,
                [view(a), k.as_bytes().to_vec()].concat(),
                value(a.field(k)),
            );
        }
        for (i, x, k) in [
            (11, p.contrast as u8, p.contrast.keyword()),
            (12, p.dark as u8, p.color_scheme()),
            (13, p.gamut as u8, p.gamut.keyword()),
            (15, p.display_mode as u8, p.display_mode.keyword()),
            (19, p.pointer as u8, p.pointer.keyword()),
            (20, p.hover as u8, p.hover.keyword()),
            (23, p.update as u8, p.update.keyword()),
        ] {
            if b <= 65536 {
                f.case(6, [i, x], Value::str(k).to_bytes())
            }
        }
    }
    for k in ["folded", "open", "continuous"] {
        f.case(
            7,
            k,
            Posture::from_keyword(k)
                .map_or(!0, |x| x as u32)
                .to_le_bytes(),
        )
    }
    for b in [0u32, 1, !0] {
        let p = Posture::from_bits(b);
        f.case(8, b.to_le_bytes(), [p as u8]);
        f.case(6, [16, p as u8], Value::str(p.keyword()).to_bytes());
    }
    for (cols, rows) in [(2u32, 1u32), (0, 1), (1, 0), (1, 1)] {
        let fold = Fold {
            cols,
            rows,
            posture: Posture::Folded,
        };
        f.case(
            5,
            [cols.to_le_bytes(), rows.to_le_bytes()].concat(),
            [fold.validate().is_ok() as u8],
        );
        let a = Viewport {
            fold,
            device_pixel_ratio: Some(1.25),
            ..v
        };
        for k in FIELDS {
            f.case(
                2,
                [view(a), k.as_bytes().to_vec()].concat(),
                value(a.field(k)),
            )
        }
    }
    for x in [f64::NAN, f64::INFINITY, 0., -1., 1.] {
        for a in [
            Viewport { width: x, ..v },
            Viewport { height: x, ..v },
            Viewport {
                keyboard_height: x,
                ..v
            },
            Viewport {
                device_pixel_ratio: Some(x),
                ..v
            },
        ] {
            f.case(4, view(a), [a.validate().is_ok() as u8])
        }
    }
    for (x, y, c, r, g) in [
        (0., 0., 0, 0, f64::NAN),
        (0., 0., u32::MAX, 2, -1.),
        (0., 0., 1, 1, 1.),
        (100., 100., 1, 2, 100.),
        (0., 0., 134217728, 1, 0.),
        (951., 669., 1, 1, 40.),
        (951., 669., 2, 1, 40.),
        (100., 100., 2, 2, 0.),
        (100., 100., 0, 1, 0.),
        (100., 100., 1, 0, 0.),
        (100., 100., 2, 1, 100.),
        (100., 100., 2, 1, -1.),
        (100., 100., 2, 1, f64::NAN),
        (432., 200., 3, 7, 1.1),
        (100., 100., 65536, 65536, 1.),
        (100., 100., 65537, 4294901761, 0.),
        (100., 100., 65535, 65537, 1.),
        (f64::INFINITY, 5., 2, 1, 1.),
    ] {
        let mut d = Vec::new();
        match even_segments(x, y, c, r, g) {
            Ok(a) => {
                d.push(0);
                for z in a.into_iter().flatten() {
                    d.extend(if z.is_nan() {f64::NAN} else {z}.to_le_bytes())
                }
            }
            Err(e) => {
                d.push(1);
                d.extend(e.as_bytes())
            }
        }
        f.case(3, grid(x, y, c, r, g), d);
    }
}
mod facts {
    use super::a::viewport::*;
    include!("adapter/facts.rs");
}
