use std::cell::Cell;
thread_local! {
    static GROUP_ANSWER: Cell<Option<bool>>=const{Cell::new(None)};
    static SIDE_CALLS: Cell<usize>=const{Cell::new(0)};
    static ASKED: Cell<bool>=const{Cell::new(false)};
}
pub mod grouped {
    use super::*;
    pub fn grouped_choice(_: &[Attr], _: &[Attr], _: &[Attr]) -> Result<bool, LowerError> {
        assert!(!ASKED.replace(true));
        Ok(GROUP_ANSWER.get().unwrap())
    }
    pub fn side_rows(_: &[Attr], _: &[Attr], _: Span) -> Vec<Attr> {
        SIDE_CALLS.set(SIDE_CALLS.get() + 1);
        vec![]
    }
    pub fn split(_: &[Attr]) -> (Vec<Attr>, Vec<Attr>) {
        (vec![], vec![])
    }
}
include!("class_scroll.rs");

fn sample_cover(tag: &str, which: [&str; 3], answer: bool) {
    let span = Span::point(94, 2);
    let id = |name: &str| Expr::Ident(name.into(), span);
    let attrs = |name: &str| {
        if name.is_empty() {
            vec![]
        } else {
            vec![Attr {
                name: name.into(),
                value: Expr::Str("auto".into(), span),
                span,
                written: true,
            }]
        }
    };
    let mut own = attrs(which[0]);
    own.push(Attr {
        name: "class".into(),
        value: Expr::Ternary(
            Box::new(id("flag")),
            Box::new(id("A")),
            Box::new(id("B")),
            span,
        ),
        span,
        written: true,
    });
    let a = attrs(which[1]);
    let b = attrs(which[2]);
    let mut input = vec![];
    for list in [&own, &a, &b] {
        let data = Stream::attrs(list).data;
        input.push(u8::try_from(data.len()).unwrap());
        input.extend(data);
    }
    SIDE_CALLS.set(0);
    ASKED.set(false);
    GROUP_ANSWER.set(Some(answer));
    let calls = if tag == "sheet" {
        scroll_sheet(&own, &a, span);
        SIDE_CALLS.get()
    } else {
        let cx = Lowerer(&());
        let style = |name: &str| {
            if name == "A" {
                Some(a.as_slice())
            } else {
                Some(b.as_slice())
            }
        };
        rows_mapped(&own, &style, &[], Some((&cx, tag)), None).unwrap();
        let calls = SIDE_CALLS.get();
        assert!(calls == 0 || calls == 2);
        calls / 2
    };
    let reply = if ASKED.get() { 1 + u8::from(answer) } else { 0 };
    emit("class_cover", tag, &input, calls as u64, &[reply]);
    GROUP_ANSWER.set(None);
}
pub fn covers() {
    for tag in ["scroll", "sheet", "text", "list"] {
        for own in ["", "overflow-x", "overflow-y", "color"] {
            for left in ["", "overflow-x", "overflow-y", "width"] {
                for right in ["", "overflow-y", "overflow-x", "width"] {
                    if tag == "sheet" && !right.is_empty() {
                        continue;
                    }
                    sample_cover(tag, [own, left, right], false);
                    if tag == "list" {
                        sample_cover(tag, [own, left, right], true);
                    }
                }
            }
        }
    }
}
