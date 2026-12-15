use super::{run, text, Doc};
use contract_syntax::{Expanded, File, PropertyDecl};
pub fn check_suggestions(e: &Expanded, f: &File, ps: &[PropertyDecl]) -> Vec<SuggestionCheck> {
    let mut d = Doc::expanded(f, e);
    d.add_properties(ps);
    let data = run(22, &d);
    let mut b = &data[..];
    let mut out = vec![];
    while !b.is_empty() {
        let tag = b[0];
        b = &b[1..];
        out.push(match tag {
            0 => SuggestionCheck::Keep,
            1 => {
                let mut names = vec![];
                while b[0] != 0 {
                    b = &b[1..];
                    names.push(text(&mut b))
                }
                b = &b[1..];
                SuggestionCheck::Widen(names)
            }
            2 => {
                let r = text(&mut b);
                let rule = ["frame", "expr", "set", "stays", "whole"]
                    .into_iter()
                    .find(|s| *s == r)
                    .unwrap();
                SuggestionCheck::Drop {
                    rule,
                    reason: text(&mut b),
                }
            }
            _ => unreachable!(),
        })
    }
    out
}
