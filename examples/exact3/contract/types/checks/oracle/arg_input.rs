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
        let mut t = Self::raw(args);
        t.p[2] = s.sounds.len() as u32;
        t.p[3] = t.p.len() as u32;
        t.p[4] = owner.is_some() as u32;
        t.p[5] = crate::frame_commands::is(name) as u32;
        t.owner = owner.cloned().unwrap_or_default();
        for key in &s.sounds {
            let pair = t.text(key);
            t.p.extend(pair)
        }
        t
    }
    pub fn expr(e: &'a Expr) -> Self {
        Self::raw(std::slice::from_ref(e))
    }
    pub fn raw(args: &'a [Expr]) -> Self {
        let mut t = Self {
            p: vec![args.len() as u32, 0, 0, 0, 0, 0],
            names: String::new(),
            owner: String::new(),
            items: args.iter().collect(),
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

impl<'a> Args<'a> {
    pub fn attr(
        a: &'a contract_syntax::Attr,
        scope: &crate::Scope,
        s: &Shapes,
        surface: bool,
    ) -> Self {
        use crate::{Ref, Ty};
        let mut q = Self::expr(&a.value);
        q.p[0] = surface as u32;
        q.p[2] = s.style_attr.is_some_and(|test| test(&a.name)) as u32;
        q.p[3] = crate::component::handler_attr(&a.name) as u32;
        if let Expr::Ident(key, _) | Expr::Call(key, ..) = &a.value {
            q.p[4] = match scope.lookup(key) {
                None => 0,
                Some((Ref::Prop(_) | Ref::Action(_), Ty::Action(_))) => 2,
                Some(_) => 1,
            };
            q.p[5] = s.fns.contains_key(key) as u32;
            if let Some(owner) = s.actions.get(key) {
                q.p[4] |= 4;
                q.owner = owner.clone();
            }
        }
        q
    }
}
pub const ATTR_IDS: &[&str] = &[
    "",
    "type-surface-argument",
    "type-class-name",
    "type-condition",
    "type-handler-action",
];
