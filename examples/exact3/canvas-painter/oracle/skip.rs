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

fn main() {
    let which = std::env::args().nth(1).unwrap();
    let expected = probe!(stock, which.as_str());
    let got = probe!(port, which.as_str());
    if got != expected {
        eprintln!("FAIL {which} {got:?} instead of {expected:?}");
        std::process::exit(1)
    }
}
