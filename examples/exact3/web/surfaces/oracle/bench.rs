include!("abi/surfaces.rs");
use std::{hint::black_box, time::Instant};

const HTML: &str = r#"<div data-exact-island="exact-island/a">Safe</div>"#;
const MODULE: &str = " // dropped\n const msg = \"— € 🚀\";\nexport default msg;\n";
const STYLE: &str = "if(node.getAttribute(name)!==String(value))node.setAttribute(name,value);";

fn sample(which: usize, k: bool, iterations: u32) -> (u128, u64, usize) {
    let input = [HTML, MODULE, STYLE][which];
    let now = Instant::now();
    let mut check = 0;
    let mut capacity = 0;
    for _ in 0..iterations {
        let id = black_box("s1");
        let s = black_box(input);
        let bytes = if k {
            let mut buf = vec![0; [s.len() + id.len() + 40, s.len() + 1, s.len() + 512][which]];
            let n = match which {
                0 => web_emit_deferred_slot_template(id.as_bytes(), s.as_bytes(), &mut buf),
                1 => web_emit_module_js(s.as_bytes(), &mut buf),
                _ => web_rewrite_dynamic_styles_to_cssom(s.as_bytes(), &mut buf),
            }
            .unwrap();
            buf.truncate(n.try_into().unwrap());
            buf
        } else {
            match which {
                0 => emit_deferred_slot_template(id, s).unwrap(),
                1 => emit_module_js(s),
                _ => rewrite_dynamic_styles_to_cssom(s),
            }
            .into_bytes()
        };
        capacity = bytes.capacity();
        check += black_box(bytes).iter().map(|b| *b as u64).sum::<u64>();
    }
    (now.elapsed().as_nanos(), check, capacity)
}
fn main() {
    for (which, name) in ["template", "module", "cssom"].iter().enumerate() {
        let mut expected = None;
        let iterations = 20000;
        for i in 0..8 {
            let mut ns = [0; 3];
            let mut caps = [0; 3];
            for j in 0..3 {
                let idx = if j == 2 { 2 } else { (i + j) % 2 };
                let (t, result, capacity) = sample(which, idx == 1, iterations);
                assert_eq!(*expected.get_or_insert(result), result);
                ns[idx] = t;
                caps[idx] = capacity;
            }
            if i > 0 {
                println!(
                    "{name} {iterations} {} {} {} {} {}",
                    ns[0], ns[1], ns[2], caps[0], caps[1]
                );
            }
        }
    }
}
