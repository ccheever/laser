mod module_cases;
mod module {
    include!(concat!(env!("TMPDIR"), "/drawing_module.rs"));
}
include!(concat!(env!("TMPDIR"), "/pixels.rs"));
#[path = "adapter/wire.rs"]
mod wire;
#[allow(dead_code)]
mod drawing_layout {
    include!(concat!(env!("TMPDIR"), "/drawing_layout.rs"));
}
mod events {
    include!(concat!(env!("TMPDIR"), "/replace.rs"));
}
include!(concat!(env!("TMPDIR"), "/turn.rs"));

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|x| format!("{x:02x}")).collect()
}
const SOURCE: &str = include_str!(concat!(env!("RUST_TREE"), "/web/src/mutation.js"));
fn hook(s: &str, script: &str, mode: u8) {
    let (status, answer) = match turn(s, (mode != 0).then_some((script, mode == 2))) {
        Ok(v) => (0, v),
        Err(e) => (5, e),
    };
    println!(
        "turn\t{mode}\t{}\t{}\t{status}\t{}",
        hex(s.as_bytes()),
        hex(script.as_bytes()),
        hex(answer.as_bytes())
    );
}
fn main() {
    for mode in 0..=2 {
        hook(SOURCE, "", mode);
    }
    for anchor in [RUNTIME_HOOK, END_HOOK]
        .into_iter()
        .chain(TURN_HOOKS.map(|x| x.0))
    {
        for n in [0, 2] {
            hook(&SOURCE.replace(anchor, &anchor.repeat(n)), "", 1);
        }
    }
    let mut seed = 7941u32;
    for i in 0..15 {
        let mut anchors = [RUNTIME_HOOK, END_HOOK, TURN_HOOKS[0].0, TURN_HOOKS[1].0];
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        anchors.rotate_left((seed >> 30) as usize);
        let text = anchors.join(&format!("λ{seed}"));
        hook(&text, if i < 4 { anchors[i] } else { "→" }, (i % 3) as u8);
    }
    hook("", "", 0);
    hook("/*draw.runtime*//*draw.begin*//*draw.abort*/", END_HOOK, 1);
    // Exercise the same public library used to compile the Caltrain drawer.
    let entry = std::path::Path::new(env!("RUST_TREE"))
        .join("web/tests/caltrain-home/drawing-regressions.contract");
    drawing_layout::vectors(&entry);
    drawing_layout::differences();
    module_cases::vectors();
    drawing::vectors();
    drawing::manifests();
    let layout = exact_static_web::drawing_layout::Layout::from_contract(&entry, "map").unwrap();
    assert!(layout.rust().contains("Arg0Row"));
}

type ResolveInput<'a> = dyn FnMut(&std::path::Path) -> std::io::Result<std::path::PathBuf> + 'a;
mod provenance {
    use std::{borrow::Cow, path::Path};
    include!(concat!(env!("TMPDIR"), "/key.rs"));
}
mod routes {
    include!(concat!(env!("TMPDIR"), "/select.rs"));
}
mod sanitize {
    include!(concat!(env!("TMPDIR"), "/escape.rs"));
}
#[allow(dead_code)]
mod drawing {
    use crate::{
        drawing_layout::{Layout, Writer},
        module,
    };
    include!(concat!(env!("TMPDIR"), "/quote.rs"));
    include!(concat!(env!("TMPDIR"), "/drawing.rs"));
    include!("carrier_cases.rs");
}
