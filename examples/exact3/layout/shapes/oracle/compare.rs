// Differential driver only. Geometry and sorting stay inside each implementation.
mod k {
    include!(concat!(env!("SHAPE_ABI"), "/shapes.rs"));
}
use exact_layout_shapes::{PlacedShape, ShapeOutside, WrapFlow};
use exact_layout_unit::{LayoutPoint, LayoutRect, LayoutSize, LayoutUnit};
use std::cell::RefCell;
use std::io::{BufWriter, Write};

fn unit(v: i32) -> LayoutUnit {
    LayoutUnit::from_raw(v)
}
#[derive(Default)]
struct Batch {
    rows: Vec<i32>,
    points: Vec<i32>,
    data: Vec<u8>,
}
impl Batch {
    fn encode(shapes: &[PlacedShape]) -> Self {
        let mut b = Batch::default();
        for s in shapes {
            let mut row = [0; 17];
            row[1] = s.origin.x.raw();
            row[2] = s.origin.y.raw();
            row[3] = s.shape_margin.raw();
            row[4] = match s.wrap_flow {
                WrapFlow::Both => 0,
                WrapFlow::Start => 1,
                WrapFlow::End => 2,
                WrapFlow::Clear => 3,
            };
            match &s.shape {
                ShapeOutside::Inset { rect, radii } => {
                    row[5..9].copy_from_slice(&[
                        rect.x.raw(),
                        rect.y.raw(),
                        rect.width.raw(),
                        rect.height.raw(),
                    ]);
                    for (dst, r) in row[9..].chunks_exact_mut(2).zip(radii) {
                        dst.copy_from_slice(&[r.width.raw(), r.height.raw()]);
                    }
                }
                ShapeOutside::Circle { cx, cy, r } => {
                    row[0] = 1;
                    row[5..8].copy_from_slice(&[cx.raw(), cy.raw(), r.raw()]);
                }
                ShapeOutside::Ellipse { cx, cy, rx, ry } => {
                    row[0] = 2;
                    row[5..9].copy_from_slice(&[cx.raw(), cy.raw(), rx.raw(), ry.raw()]);
                }
                ShapeOutside::Polygon { points, even_odd } => {
                    row[0] = 3;
                    row[5..8].copy_from_slice(&[
                        b.points.len() as i32,
                        points.len() as i32,
                        *even_odd as i32,
                    ]);
                    for p in points {
                        b.points.extend([p.x.raw(), p.y.raw()]);
                    }
                }
                ShapeOutside::AlphaMask {
                    width,
                    height,
                    threshold,
                    data,
                } => {
                    row[0] = 4;
                    row[5..12].copy_from_slice(&[
                        b.data.len() as i32,
                        data.len() as i32,
                        *threshold as i32,
                        *width as i32,
                        (*width as u64 >> 32) as i32,
                        *height as i32,
                        (*height as u64 >> 32) as i32,
                    ]);
                    b.data.extend(data);
                }
            }
            b.rows.extend(row);
        }
        b
    }
    fn free(&self, w: i32, t: i32, b: i32, work: &mut [u64]) -> u64 {
        k::sh_free_inline_segments(w, t, b, &self.rows, &self.points, &self.data, work).unwrap()
    }
    fn next(&self, y: i32) -> i64 {
        k::sh_next_band_y(y, &self.rows, &self.points, &self.data).unwrap()
    }
}
#[derive(Default)]
struct Replay {
    count: usize,
    retries: usize,
    file: Option<BufWriter<std::fs::File>>,
}
thread_local! {static LOG: RefCell<Replay>=RefCell::new(Replay::default());}

fn same(w: i32, t: i32, b: i32, shapes: &[PlacedShape]) {
    let batch = Batch::encode(shapes);
    let expected = exact_layout_shapes::free_inline_segments(unit(w), unit(t), unit(b), shapes);
    let mut edges = [0; 2];
    for (i, y) in [t, b].into_iter().enumerate() {
        edges[i] =
            exact_layout_shapes::next_band_y(unit(y), shapes).map_or(i32::MIN, LayoutUnit::raw);
        assert_eq!(batch.next(y), edges[i] as i64, "y={y} {shapes:?}");
    }
    let mut cap = 0;
    let mut retries = 0;
    let mut gaps = Vec::new();
    loop {
        let mut buf = vec![u64::MAX; cap + 2];
        let n = batch.free(w, t, b, &mut buf[1..=cap]);
        assert_eq!((buf[0], buf[cap + 1]), (u64::MAX, u64::MAX));
        if n >> 32 == 1 {
            let min = n as u32 as usize;
            assert!(min > cap);
            cap = min.max(cap * 2);
            retries += 1;
            assert!(cap <= 1 << 22);
            continue;
        }
        assert_eq!(n, expected.len() as u64, "{w} {t} {b} {shapes:?}");
        for (i, (a, z)) in expected.iter().enumerate() {
            let pair = [a.raw(), z.raw()];
            assert_eq!(
                buf[i + 1],
                ((pair[0] as u64) << 32) | pair[1] as u64,
                "gap {i} {w} {t} {b} {shapes:?}"
            );
            gaps.push(pair);
        }
        break;
    }
    LOG.with_borrow_mut(|log| {
        log.count += 1;
        log.retries += retries;
        if let Some(f) = &mut log.file {
            writeln!(
                f,
                "[{w},{t},{b},{:?},{:?},{:?},{cap},{edges:?},{gaps:?}]",
                batch.rows, batch.points, batch.data
            )
            .unwrap();
        }
    });
}
mod fixtures {
    include!(concat!(env!("TMPDIR"), "/fixtures.rs"));
    fn free_inline_segments(
        w: LayoutUnit,
        t: LayoutUnit,
        b: LayoutUnit,
        s: &[PlacedShape],
    ) -> Vec<(LayoutUnit, LayoutUnit)> {
        super::same(w.raw(), t.raw(), b.raw(), s);
        exact_layout_shapes::free_inline_segments(w, t, b, s)
    }
    fn next_band_y(y: LayoutUnit, s: &[PlacedShape]) -> Option<LayoutUnit> {
        super::same(2560, y.raw(), y.raw().saturating_add(1), s);
        exact_layout_shapes::next_band_y(y, s)
    }
}
fn boundaries() {
    for m in [-1, 0, 1, 192, 320, i32::MAX] {
        let mut s = PlacedShape::new(ShapeOutside::Circle {
            cx: unit(1280),
            cy: unit(1280),
            r: unit(320),
        });
        s.shape_margin = unit(m);
        same(2560, 1280, 1344, &[s]);
    }
    for (w, t, b) in [
        (0, 1, 2),
        (-1, 0, 1),
        (1, 0, 0),
        (1, 2, 1),
        (i32::MAX, i32::MIN, i32::MAX),
    ] {
        same(w, t, b, &[]);
    }
    let mut seed = 92847u64;
    let mut rand = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as i32
    };
    for i in 0..8192 {
        let mut points = Vec::new();
        for j in 0..8 {
            let x = if j % 2 == 0 {
                i32::MIN + (rand() & 31)
            } else {
                i32::MAX - (rand() & 31)
            };
            let y = if j % 4 < 2 {
                i32::MAX - (rand() & 31)
            } else {
                i32::MIN + (rand() & 31)
            };
            points.push(LayoutPoint {
                x: unit(x),
                y: unit(y),
            });
        }
        if i % 3 == 0 {
            points[5] = points[2];
        }
        let mut s = PlacedShape::new(ShapeOutside::Polygon {
            points,
            even_odd: i % 2 == 0,
        });
        s.shape_margin = unit(i % 7);
        let t = rand() & 63;
        same(i32::MAX, t, t + 1, &[s]);
    }
}
fn spill_partial_rows_and_limits() {
    for width in [0, 1, 5, 57, usize::MAX] {
        let mut s = PlacedShape::new(ShapeOutside::AlphaMask {
            width,
            height: usize::MAX,
            threshold: 22,
            data: [22, 23].repeat(72),
        });
        s.origin.x = unit(3);
        for n in [0, 1, 3, 17, 51] {
            same(20000, -1, 9600, &vec![s.clone(); n]);
        }
        s.origin.y = unit(i32::MAX - 3);
        same(i32::MAX, i32::MIN, i32::MAX, &[s]);
    }
    for flow in [
        WrapFlow::Start,
        WrapFlow::End,
        WrapFlow::Clear,
        WrapFlow::Both,
    ] {
        let mut s = PlacedShape::new(ShapeOutside::Circle {
            cx: unit(i32::MAX),
            cy: unit(i32::MIN),
            r: unit(i32::MAX),
        });
        s.shape_margin = unit(i32::MAX);
        s.wrap_flow = flow;
        for y in [-1, 0, 1, i32::MAX - 1] {
            same(i32::MAX, y, i32::MAX, std::slice::from_ref(&s));
        }
    }
}
fn coincident_crossings_and_chunked_vertices() {
    for loops in [1, 2, 3, 8, 9] {
        let points = [(0, 0), (192, 128), (0, 128), (192, 0)].map(|(x, y)| LayoutPoint {
            x: unit(x),
            y: unit(y),
        });
        for even_odd in [true, false] {
            let mut s = PlacedShape::new(ShapeOutside::Polygon {
                points: points.into_iter().cycle().take(4 * loops).collect(),
                even_odd,
            });
            for m in [0, 13] {
                s.shape_margin = unit(m);
                for t in [-13, 0, 1, 63, 64, 65, 127, 128] {
                    same(300, t, t + 1, std::slice::from_ref(&s));
                }
            }
        }
    }
}
fn generated_bands() {
    let mut seed = 8272119u64;
    let mut rand = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32
    };
    let coord = |n: u32| {
        unit(match n % 31 {
            0 => i32::MIN,
            1 => i32::MAX,
            2 => n as i32,
            3 => 0,
            _ => (n % 960) as i32 - 160,
        })
    };
    let mut group = Vec::new();
    for i in 0..30000 {
        let mut u = || coord(rand());
        let mut s = PlacedShape::new(match i % 5 {
            0 => ShapeOutside::Inset {
                rect: LayoutRect {
                    x: u(),
                    y: u(),
                    width: u(),
                    height: u(),
                },
                radii: std::array::from_fn(|_| LayoutSize {
                    width: u(),
                    height: u(),
                }),
            },
            1 => ShapeOutside::Ellipse {
                cx: u(),
                cy: u(),
                rx: u(),
                ry: u(),
            },
            2 => ShapeOutside::Circle {
                cx: u(),
                cy: u(),
                r: u(),
            },
            3 => ShapeOutside::Polygon {
                points: (0..i % 13)
                    .map(|_| LayoutPoint { x: u(), y: u() })
                    .collect(),
                even_odd: i % 2 == 0,
            },
            _ => ShapeOutside::AlphaMask {
                width: (rand() % 19) as usize,
                height: (rand() % 17) as usize,
                threshold: rand() as u8,
                data: (0..rand() % 154).map(|_| rand() as u8).collect(),
            },
        });
        s.wrap_flow = match rand() % 8 {
            0 => WrapFlow::End,
            1 => WrapFlow::Start,
            2 => WrapFlow::Clear,
            _ => WrapFlow::Both,
        };
        if i % 3 != 0 {
            s.origin = LayoutPoint {
                x: coord(rand()),
                y: coord(rand()),
            };
        }
        if i % 2 == 1 {
            s.shape_margin = coord(rand());
        }
        let t = coord(rand()).raw();
        let b = if i % 11 == 0 {
            coord(rand()).raw()
        } else {
            t.saturating_add((rand() % 351) as i32)
        };
        let w = if i % 7 == 0 {
            coord(rand()).raw()
        } else {
            1600
        };
        same(w, t, b, std::slice::from_ref(&s));
        group.push(s);
        if group.len() == 5 {
            same(w, t, b, &group);
            group.clear();
        }
    }
}

mod bench;
fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        return bench::measure(&mode);
    }
    let file = std::fs::File::create(concat!(env!("TMPDIR"), "/cases.jsonl")).unwrap();
    LOG.with_borrow_mut(|log| log.file = Some(BufWriter::new(file)));
    fixtures::run();
    let mixed = bench::mixed();
    for j in 0..16 {
        same(2560, 64 * j, 64 * j + 64, &mixed);
    }
    LOG.with_borrow(|log| println!("{} original and benchmark fixture inputs", log.count));
    boundaries();
    spill_partial_rows_and_limits();
    coincident_crossings_and_chunked_vertices();
    generated_bands();
    LOG.with_borrow_mut(|log| {
        log.file.take().unwrap().flush().unwrap();
        println!(
            "{} bands, {} edges, {} capacity refusals with retry",
            log.count,
            log.count * 2,
            log.retries
        );
    });
}
