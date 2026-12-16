use super::*;
use serde_json::{Value, json};

pub(crate) fn harvest(cases: &mut Vec<Value>) {
    use forma::Kind::*;
    let kinds = [
        Color, Length, Number, BoxShadow, TextShadow, Duration, Easing, Type, Family,
    ];
    let span = Span::default();
    let attr = |n: &str, x: &str| Attr {
        name: n.into(),
        value: Expr::Str(x.into(), span),
        span,
        written: true,
    };
    for k in kinds {
        for name in [
            "color",
            "border-radius",
            "padding",
            "background-color",
            "font-family",
            "font",
            "line-height",
            "font-weight",
            "opacity",
            "box-shadow",
            "text-shadow",
            "flex",
            "testId",
        ] {
            let a = attr(name, "dial");
            let ids: Vec<_> = crate::tags::rows(&a).iter().map(|r| *r as u8).collect();
            cases.push(json!([
                "theme_inherit_kind",
                [k as u32, ids],
                unsaid_kind(k, &a)
            ]));
        }
    }
    for flags in [vec![], vec![0], vec![1], vec![0, 1, 1, 0, 1]] {
        let entries: Vec<_> = flags
            .iter()
            .enumerate()
            .map(|(i, f)| ThemeEntry {
                inherited: *f == 1,
                name: i.to_string(),
                role: None,
                value: String::new(),
                slices: vec![],
                kind: Color,
                span,
            })
            .collect();
        let indices: Vec<_> = dials(&entries)
            .iter()
            .map(|d| d.0.parse::<u32>().unwrap())
            .collect();
        cases.push(json!(["theme_inherit_dials", [flags], indices]));
    }
    for with in [false, true] {
        let mut data = String::new();
        let mut ds = Vec::new();
        let mut pairs = Vec::new();
        if with {
            for (name, k) in [
                ("control.accent", Color),
                ("control.radius", Length),
                ("tint", Color),
                ("tint", Length),
            ] {
                ds.extend([data.len(), name.len(), k as usize]);
                data += name;
                pairs.push((name.to_owned(), k));
            }
        }
        let mut attrs = vec![
            attr("color", "#123456"),
            attr("color", "control.accent"),
            attr("border-radius", "control.radius"),
            attr("padding", "tint"),
            attr("color", "tint"),
            attr("background-color", "control.accent"),
        ];
        attrs.push(Attr {
            value: Expr::Ident("tint".into(), span),
            ..attr("color", "")
        });
        let mut words = vec![];
        let mut styles = vec![];
        let mut kept = vec![];
        let mut omitted = vec![];
        let mut steps = [0u64; 3];
        let mut scan = [0u64; 3];
        for (i, a) in attrs.iter().enumerate() {
            let ids: Vec<_> = crate::tags::rows(a).iter().map(|r| *r as u8).collect();
            let text = if let Expr::Str(s, _) = &a.value {
                Some(s.as_str())
            } else {
                None
            };
            let read = unsaid(&pairs, a, &[]);
            let mut work = [0u64; 3];
            if let Some(t) = text {
                let hit = pairs.iter().position(|(n, _)| n == t);
                work = [
                    hit.map_or(pairs.len(), |i| i + 1) as u64,
                    hit.is_some() as _,
                    hit.is_none() as _,
                ];
                if with {
                    for j in 0..3 {
                        steps[j] += work[j];
                        if omitted.is_empty() {
                            scan[j] += work[j];
                        }
                    }
                }
            }
            cases.push(json!(["theme_inherit",[data,ds,text.is_some(),text.unwrap_or(""),ids],{"ret":read as u32,"work":work}]));
            words.extend([
                text.map_or(u32::MAX, |_| data.len() as u32),
                text.unwrap_or("").len() as u32,
                styles.len() as u32,
                ids.len() as u32,
            ]);
            styles.extend(ids);
            data += text.unwrap_or("");
            if read { omitted.push(i) } else { kept.push(i) }
        }
        for mode in 0..3 {
            let unchanged = mode == 0 && omitted.is_empty();
            let saved = if mode == 2 { omitted.clone() } else { vec![] };
            let retained = if unchanged { vec![] } else { kept.clone() };
            let mut work = steps.to_vec();
            if mode == 0 {
                for j in 0..3 {
                    work[j] += scan[j];
                }
            }
            if unchanged {
                work = scan.to_vec();
            }
            work.extend([retained.len() as u64, saved.len() as u64]);
            cases.push(
                json!(["theme_inherit_partition",[data,ds,words,styles,mode],
                {"ret":if unchanged{3}else{0},"work":work,"kept":retained,"omitted":saved}]),
            );
        }
    }
}
