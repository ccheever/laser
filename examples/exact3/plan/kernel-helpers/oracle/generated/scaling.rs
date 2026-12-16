// Growth of the two inputs an audit found quadratic: a linear chain of
// views for head_of and a decorations record with N spans. Each size is
// timed five times and the fastest run kept, for both APIs.
use crate::{decorations, head};
use exact_kernel_style::{NodeType, PropId, PropList};
use exact_plan_kernel_helpers as stock;
use std::time::Instant;

fn best(mut f: impl FnMut()) -> u128 {
    (0..5)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed().as_nanos()
        })
        .min()
        .unwrap()
}

pub fn run() {
    let sizes = [1000usize, 2000, 4000, 8000];
    let mut k_head = Vec::new();
    let mut k_decode = Vec::new();
    for &n in &sizes {
        let mut title = PropList::new();
        title.set(PropId::HeadTitle, "t".into());
        let plain = PropList::new();
        let kids: Vec<Vec<u32>> = (0..n as u32)
            .map(|i| if i + 1 < n as u32 { vec![i + 1] } else { vec![] })
            .collect();
        let ty = |i: u32| if i + 1 == n as u32 { NodeType::Head } else { NodeType::View };
        let props = |i: u32| if i + 1 == n as u32 { &title } else { &plain };
        let a = stock::head::head_of(vec![0], |i| {
            kids.get(i as usize).map(|k| (ty(i), props(i), stock::head::Children::ids(k)))
        });
        let b = head::head_of(vec![0], |i| {
            kids.get(i as usize).map(|k| (ty(i), props(i), head::Children::ids(k)))
        });
        assert_eq!(a.title, b.title);
        let rust = best(|| {
            stock::head::head_of(vec![0], |i| {
                kids.get(i as usize).map(|k| (ty(i), props(i), stock::head::Children::ids(k)))
            });
        });
        let k = best(|| {
            head::head_of(vec![0], |i| {
                kids.get(i as usize).map(|k| (ty(i), props(i), head::Children::ids(k)))
            });
        });
        println!("scale head_of n={n} rust_ns={rust} k_ns={k}");
        k_head.push(k);
        let spans: Vec<String> = (0..n)
            .map(|i| format!(r#"{{"name":"s{i}","start":{i},"end":{}}}"#, i + 1))
            .collect();
        let text = format!(r#"{{"value":"x","spans":[{}]}}"#, spans.join(","));
        assert_eq!(
            format!("{:?}", stock::decorations::decode(&text)),
            format!("{:?}", decorations::decode(&text))
        );
        let rust = best(|| {
            stock::decorations::decode(&text).unwrap();
        });
        let k = best(|| {
            decorations::decode(&text).unwrap();
        });
        println!("scale decode n={n} rust_ns={rust} k_ns={k}");
        k_decode.push(k);
    }
    // Linear work doubles per doubling of n, quadratic quadruples; eight
    // times the input allows a generous 16x (quadratic would be 64x).
    for (name, times) in [("head_of", &k_head), ("decode", &k_decode)] {
        let growth = times[3] as f64 / times[0].max(1) as f64;
        println!("scale {name} growth_8x={growth:.2}");
        assert!(growth < 16.0, "{name} grows {growth:.2}x for 8x the input");
    }
}
