use std::borrow::Cow;
mod rust {
    use super::*;
    include!(env!("REFERENCE"));
    include!(env!("SEEDS"));
    pub(super) fn exercise(css: &str, from: &str, to: &str) {
        let changed = seed_css(css, from, to);
        for input in [Some(css), Some(from), Some(to), changed.as_deref().ok()]
            .into_iter()
            .flatten()
        {
            for (tag, result) in [
                html_css(input, HtmlCss::Attribute).into_owned(),
                html_css(input, HtmlCss::StyleElement).into_owned(),
                quoted_css(input),
            ]
            .into_iter()
            .enumerate()
            {
                println!("{tag} {} {}", hex(input), hex(&result));
            }
        }
    }
}
use rust::escape;

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    if std::env::args().len() == 1 {
        for (_, key, _, _) in rust::SEEDS {
            println!("{key}");
        }
        return;
    }
    let inputs = std::env::args().skip(1).collect::<Vec<_>>();
    assert_eq!(inputs.len(), rust::SEEDS.len());
    for (css, (_, _, from, to)) in inputs.iter().zip(rust::SEEDS) {
        rust::exercise(css, from, to);
    }
    for css in ["", "cx:1px;cx:2px;", "cx:1px;"] {
        rust::exercise(css, "cx:", "cy:");
    }
}
