use super::*;
use std::cell::{Cell, RefCell};

#[derive(Clone)]
struct Choice(u8);
impl Choice {
    fn row(_: &Expr, at: Span) -> Self {
        Self(if at.line == 20 { 32 } else { 8 })
    }
    fn unwritten(_: Span) -> Self {
        Self(16)
    }
    fn choose(
        _: Expr,
        yes: Self,
        no: Self,
        name: Option<&str>,
        _: Option<Span>,
    ) -> Result<Self, LowerError> {
        assert!(name.is_some());
        Ok(Choice(yes.0 | no.0))
    }
}
struct Choices {
    existing: Option<Choice>,
    class: Option<Choice>,
    seen: RefCell<String>,
}
impl Choices {
    fn get(&self, key: &str) -> Option<&Choice> {
        if key == "border" {
            return self.existing.as_ref();
        }
        assert!(self.seen.replace(key.into()).is_empty());
        self.class.as_ref()
    }
}
#[derive(Default)]
struct Fold {
    base: Option<(Span, String)>,
    parts: Vec<(&'static str, Span)>,
    selection: Option<Choice>,
}
thread_local! {
    static READS:Cell<u8>=const{Cell::new(0)};
}
fn base_of(base: &[Attr], _: &str) -> Result<Option<(Expr, usize)>, LowerError> {
    READS.set(READS.get() + 1);
    Ok(base.first().map(|a| (a.value.clone(), 0)))
}
fn metric_in(v: &Expr) -> bool {
    matches!(v, Expr::Bool(true, _))
}
fn choose(_: Expr, _: Expr, under: Expr, _: Span) -> Result<Expr, LowerError> {
    Ok(under)
}

struct Lowerer {
    sites: Option<()>,
}
impl Lowerer {
    fn sample(&self, flags: u8, phase: u8, source: u8, hit: bool) -> Result<(), LowerError> {
        let state = if phase == 1 { "checked" } else { "disabled" };
        let class = &(flags & 32 != 0);
        let metric = flags & 4 != 0;
        let l = "border-top-color".to_string();
        let current = Span::point(20, 1);
        let row = &Attr {
            name: "border-color".into(),
            value: Expr::Bool(false, current),
            span: current,
            written: flags & 2 != 0,
        };
        let base_row = Attr {
            name: "border".into(),
            value: Expr::Bool(metric, Span::point(2, 1)),
            span: Span::point(2, 1),
            written: flags & 1 != 0,
        };
        let choices = Choices {
            existing: (flags & 16 != 0).then_some(Choice(4)),
            class: hit.then_some(Choice(64)),
            seen: RefCell::new(String::new()),
        };
        let mut folded = vec![];
        if source == 1 {
            let f = Fold {
                base: base_row
                    .written
                    .then(|| (base_row.span, base_row.name.clone())),
                parts: vec![],
                selection: choices.existing.clone(),
            };
            folded.push((
                l.clone(),
                Expr::Bool(metric, Span::point(1, 1)),
                base_row.span,
                true,
                true,
                f,
            ));
        }
        let base = if source <= 2 { vec![base_row] } else { vec![] };
        let name = if source <= 3 { l.as_str() } else { "other" };
        let implied = vec![
            (name.to_owned(), Expr::Bool(false, Span::point(5, 1))),
            ("other".to_string(), Expr::Bool(false, Span::point(6, 1))),
            (name.to_owned(), Expr::Bool(metric, Span::point(3, 1))),
        ];
        let implied: Vec<_> = implied
            .iter()
            .map(|(n, e)| (n.as_str(), e.clone()))
            .collect();
        let mut input = vec![flags, phase, source, hit.into()];
        for (n, _) in &implied {
            input.extend((n.len() as u32).to_le_bytes());
            input.extend(n.as_bytes());
        }
        let condition = Expr::Bool(true, current);
        let v = row.value.clone();
        READS.set(0);
        include!("state_fold_body.rs");
        let (_, under, _, written, _, fold) = folded.pop().unwrap();
        assert_eq!(fold.parts, [(state, current)]);
        let chosen = match under {
            Expr::None(_) => 4,
            _ => under.span().line as u8,
        };
        let mut action = u8::from(fold.base.is_some()) + 2 * u8::from(written);
        if self.sites.is_some() {
            action |= fold.selection.unwrap().0;
        }
        let mut expected = vec![READS.get(), chosen, action];
        expected.extend(choices.seen.into_inner().as_bytes());
        emit("state_fold", "", &input, 0, &expected);
        Ok(())
    }
}
pub fn run() {
    for flags in 0..64 {
        for phase in [1, 2] {
            for source in 1..=4 {
                for hit in [true, false] {
                    Lowerer {
                        sites: (flags & 8 != 0).then_some(()),
                    }
                    .sample(flags, phase, source, hit)
                    .unwrap();
                }
            }
        }
    }
}
