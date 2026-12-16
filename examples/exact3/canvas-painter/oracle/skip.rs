// Every probe observes an answer through the public Rust interface. The
// control runs the very same probe with no early return selected.
use exact_canvas::list::{Op, Writer};
use exact_canvas_painter as stock;
use exact_gpu_painter::{Allowance, Exhausted};
use k_painter as port;
use std::sync::Arc;

macro_rules! probe {
    ($p:ident,$which:expr) => {{
        use $p::{Context, Image, canvas_list, dashes::*};
        struct Empty;
        impl Unit for Empty {
            fn accept(
                &self,
                _: &mut dyn Iterator<Item = f64>,
            ) -> Result<Option<Arc<dyn Pattern>>, Unpaired> {
                Ok(None)
            }
        }
        let mut w = Writer::new();
        w.op(Op::FillRect, &[0., 0., 3., 1.]);
        let bytes = w.finish();
        match $which {
            "new" => format!("{:?}", Context::new([4, 2]).map(|_| ())),
            "size" => format!("{:?}", Context::new([4, 2]).unwrap().size()),
            "with_dashes" => {
                let mut w = Writer::new();
                w.op(Op::LineDash, &[2., 2.]);
                let result = Context::new([4, 2])
                    .unwrap()
                    .with_dashes(&Empty)
                    .translate(&[&w.finish()]);
                format!("{:?}", result.map(|p| p.0.len()))
            }
            "add_image" => format!(
                "{:?}",
                Context::new([4, 2]).unwrap().add_image(
                    "a",
                    Image {
                        width: 1,
                        height: 1,
                        pixels: vec![[0; 4]]
                    }
                )
            ),
            "publish" => format!(
                "{:?}",
                Context::new([4, 2])
                    .unwrap()
                    .translate(&[])
                    .map(|p| p.0.len())
            ),
            "sample_gradient" | "sample_image" => {
                use exact_gpu_painter::{Ink, PainterCommand};
                let mut w = Writer::new();
                let mut ctx = Context::new([4, 2]).unwrap();
                if $which == "sample_gradient" {
                    w.op(Op::LinearGradient, &[1., 0., 0., 1., 0.]);
                    w.op(Op::FillGradient, &[1.]);
                    w.op(Op::FillRect, &[0., 0., 4., 2.]);
                } else {
                    ctx.add_image(
                        "a",
                        Image {
                            width: 1,
                            height: 1,
                            pixels: vec![[0; 4]],
                        },
                    )
                    .unwrap();
                    w.op(Op::Image, &[1., 97.]);
                    w.op(Op::DrawImage, &[1., 0., 0., 1., 1., 0., 0., 4., 2.]);
                }
                let list = ctx.translate(&[&w.finish()]).unwrap();
                let sample = list
                    .0
                    .iter()
                    .find_map(|cmd| match cmd {
                        PainterCommand::Draw {
                            ink: Ink::Shaded(shade),
                            ..
                        } => Some(shade.sample(0, 0).map(f32::to_bits)),
                        _ => None,
                    })
                    .expect("expected a shaded command");
                format!("{sample:?}")
            }
            "translate" => format!(
                "{:?}",
                Context::new([4, 2])
                    .unwrap()
                    .translate(&[&bytes])
                    .map(|p| p.0.len())
            ),
            "canvas_list" => format!("{:?}", canvas_list(&[&bytes], [4, 2]).map(|p| p.0.len())),
            "again" => {
                let mut left = Allowance(1);
                let result = Centreline {
                    dots: vec![[0., 1.]],
                    runs: vec![],
                }
                .again(&mut left);
                format!("{result:?} {left:?}")
            }
            "from" => format!("{:?}", Refusal::from(Exhausted)),
            "fmt" => format!("{}", $p::CanvasError::Malformed("reason".to_owned())),
            _ => unreachable!(),
        }
    }};
}

fn compaction() {
    use std::sync::atomic::Ordering;
    let mut a = stock::Context::new([7, 9]).unwrap();
    let mut b = port::Context::new([7, 9]).unwrap();
    let (initial, _, _) = b.store_probe();
    let mut batch = Writer::new();
    for i in 0..32 {
        batch.op(Op::FillRect, &[i as f64, 0., 2., 3.]);
    }
    let bytes = batch.finish();
    let mut capacity = None;
    let mut completed = 0;
    for i in 0..128 {
        let mut lists = vec![bytes.as_slice()];
        if i % 2 == 1 {
            lists.push(b"bad");
        }
        let left = a
            .translate(&lists)
            .map(|l| l.0.len())
            .map_err(|e| format!("{e:?} {e}"));
        let right = b
            .translate(&lists)
            .map(|l| l.0.len())
            .map_err(|e| format!("{e:?} {e}"));
        assert_eq!(left, right, "FAIL callback {i}");
        assert_eq!(left.is_ok(), i % 2 == 0, "FAIL invalid control");
        completed += 1;
        let (live, head, words) = b.store_probe();
        assert_eq!(
            (live, head),
            (initial, 0),
            "FAIL temporary commands retained after {i}"
        );
        assert_eq!(
            words,
            *capacity.get_or_insert(words),
            "FAIL loan grew after warmup"
        );
        assert_eq!(
            port::CALLS.load(Ordering::Relaxed),
            completed,
            "FAIL compactor bypass at {i}"
        );
    }
    let (live, _, words) = b.store_probe();
    let calls = port::CALLS.load(Ordering::Relaxed);
    port::CHANGE.store(true, Ordering::Relaxed);
    b.translate(&[]).unwrap();
    assert_ne!(
        b.store_probe().0,
        initial,
        "FAIL ignored K result for collect"
    );
    println!("{completed} {calls} {initial} {live} {words}");
}

fn main() {
    let which = std::env::args().nth(1).unwrap();
    if which == "collect" {
        return compaction();
    }
    let expected = probe!(stock, which.as_str());
    let got = probe!(port, which.as_str());
    assert_eq!(got, expected, "FAIL {which}");
    use std::sync::atomic::Ordering;
    assert_eq!(
        port::CALLS.load(Ordering::Relaxed),
        1,
        "FAIL skipped {which}"
    );
    port::CHANGE.store(true, Ordering::Relaxed);
    let changed = probe!(port, which.as_str());
    assert_ne!(changed, expected, "FAIL ignored K result for {which}");
}
