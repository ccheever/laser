use super::ck_input::tag;
use crate::{Shapes, Ty};
use contract_syntax::{Expr, UnOp};
pub const IDS: &[&str] = &[
    "",
    "type-unknown-command",
    "type-arity",
    "type-relaunch",
    "type-prevent-default",
    "type-exit-fullscreen",
    "type-window-opacity",
    "type-hide-window",
    "type-close",
    "type-stop-propagation",
    "type-scroll-by",
    "type-remove-all-ranges",
    "type-page-zoom",
    "type-set-mode",
    "type-post-message",
    "type-root-font-size",
    "type-open-url-argument",
    "type-permission-argument",
    "type-file-picker-argument",
    "type-save-file-argument",
    "type-share-argument",
    "type-scroll-into-view",
    "type-observe",
    "type-request-midi-access",
    "type-send-midi",
    "type-play-sound",
    "type-haptic",
    "type-sound-undeclared",
];
pub struct Args<'a> {
    pub p: Vec<u32>,
    pub names: String,
    pub items: Vec<&'a Expr>,
    pub owner: String,
}
impl<'a> Args<'a> {
    fn text(&mut self, s: &str) -> [u32; 2] {
        let at = self.names.len() as u32;
        self.names.push_str(s);
        [at, s.len() as u32]
    }
    pub fn new(name: &str, args: &'a [Expr], s: &Shapes) -> Self {
        let owner = s.actions.get(name);
        let mut t = Self {
            p: vec![
                args.len() as u32,
                0,
                s.sounds.len() as u32,
                0,
                owner.is_some() as u32,
                crate::frame_commands::is(name) as u32,
            ],
            names: String::new(),
            items: args.iter().collect(),
            owner: owner.cloned().unwrap_or_default(),
        };
        let mut i = 0;
        while i < t.items.len() {
            let mut n = "";
            let mut bits = 0;
            let start = t.items.len();
            let kind = match t.items[i] {
                Expr::Str(v, _) => {
                    n = v;
                    1
                }
                Expr::Number(v, _) => {
                    bits = v.to_bits();
                    2
                }
                Expr::Unary(op, child, _) => {
                    t.items.push(child);
                    if *op == UnOp::Neg {
                        3
                    } else {
                        10
                    }
                }
                Expr::List(v, _) => {
                    t.items.extend(v);
                    4
                }
                Expr::NamedArg(v, x, _) => {
                    n = v;
                    t.items.push(x);
                    5
                }
                Expr::Call(v, fields, _) => {
                    n = v;
                    t.items.extend(fields);
                    6
                }
                Expr::Ternary(cond, x, y, _) => {
                    t.items.extend([&**cond, &**x, &**y]);
                    7
                }
                Expr::Match { some, none, .. } => {
                    t.items.extend([&**some, &**none]);
                    8
                }
                Expr::Let {
                    name, value, body, ..
                } => {
                    n = name;
                    t.items.extend([&**value, &**body]);
                    9
                }
                Expr::None(_) => 11,
                Expr::Bool(..) => 12,
                Expr::Ident(v, _) => {
                    n = v;
                    13
                }
                _ => 0,
            };
            let [a, b] = t.text(n);
            t.p.extend([
                kind,
                a,
                b,
                bits as u32,
                (bits >> 32) as u32,
                start as u32,
                (t.items.len() - start) as u32,
                u32::MAX,
                0,
                0,
                12,
                0,
                0,
                0,
                0,
                0,
            ]);
            i += 1;
        }
        t.p[1] = t.items.len() as u32;
        t.p[3] = t.p.len() as u32;
        for key in &s.sounds {
            let pair = t.text(key);
            t.p.extend(pair)
        }
        t
    }
    pub fn reply(&mut self, i: usize, ty: &Ty, s: &Shapes) {
        let at = 6 + 16 * i + 7;
        self.p[at] = tag(ty);
        let label = self.text(&ty.to_string());
        self.p[at + 1..at + 3].copy_from_slice(&label);
        if let Ty::List(inner) | Ty::BoundedList(inner, _) = ty {
            self.p[at + 3] = tag(inner);
            let label = self.text(&inner.to_string());
            self.p[at + 4..at + 6].copy_from_slice(&label);
            if let Ty::Record(name) = inner.as_ref() {
                if let Some(fields) = s.map.get(name) {
                    self.p[at + 6] = fields.len() as u32;
                    self.p[at + 7] = self.p.len() as u32;
                    for (n, t) in fields {
                        let [a, b] = self.text(n);
                        let [c, d] = self.text(&t.to_string());
                        self.p.extend([a, b, tag(t), c, d])
                    }
                }
            }
        }
    }
}
