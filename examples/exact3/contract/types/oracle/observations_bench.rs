use contract_syntax::Span;
use contract_types::{holes, Ty, TypeError, MAX_REFUSALS};
use sink::Sink;
use std::{hint::black_box, time::Instant};
include!("meter.rs");
include!(env!("CT_DIAGNOSTICS"));
#[derive(Default)]
struct ComponentTypes {
    surfaces: surface_arguments::SurfaceArguments,
}
macro_rules! sample {
    ($errors:expr) => {{
        let mut sink = Sink::default();
        sink.surfaces = Some(Default::default());
        for (i, error) in $errors.iter().enumerate() {
            sink.push(error.clone());
            let ty = if i == 20 { Ty::Bool } else { Ty::Number };
            sink.surface_arguments((i % 16) as u32, Span::point(1, 1), vec![ty]);
        }
        let c = ComponentTypes {
            surfaces: sink.surfaces.take().unwrap(),
        };
        let values = (0..24)
            .map(|i| {
                c.surface_arguments(i % 16, Span::point(1, 1))
                    .map(|v| v.to_vec())
            })
            .collect();
        (sink.errors.into(), values)
    }};
}
mod ported {
    use super::{Span, Ty};
    use sink::Sink;
    include!(env!("CT_PORTED_SINK"));
    #[derive(Default)]
    pub(super) struct ComponentTypes {
        surfaces: surface_arguments::SurfaceArguments,
    }
    pub(super) fn run(input: &[super::TypeError]) -> (Vec<super::TypeError>, Vec<Option<Vec<Ty>>>) {
        sample!(input)
    }
}

type Answers = (Vec<TypeError>, Vec<Option<Vec<Ty>>>);
fn stock(input: &[TypeError]) -> Answers {
    sample!(input)
}
fn main() {
    let input = (0..24)
        .map(|i| TypeError {
            id: if i >= 21 {
                "type-hole"
            } else {
                "type-argument"
            },
            message: format!("value {i}"),
            span: Span::point(if i == 2 { 1 } else { i }, 3),
        })
        .collect::<Vec<_>>();
    let expected = stock(&input);
    assert_eq!(expected, ported::run(&input));
    let arms: [fn(&[TypeError]) -> Answers; 3] = [stock, stock, ported::run];
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut ns = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 128 } {
                assert_eq!(f(black_box(&input)), expected);
            }
            ns[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "diagnostics arm {at} allocations {} bytes {} per batch",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", ns[0], ns[1], ns[2]);
        }
    }
}
