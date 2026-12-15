use super::*;
use serde_json::{json, Map, Value};
include!("atom_finish_body.rs");

pub fn run() {
    let span = Span::point(4, 17);
    for fields in 0u8..8 {
        for style in 0u8..3 {
            for width in [
                None,
                Some(0.0),
                Some(-0.0),
                Some(1.0),
                Some(-1.0),
                Some(2.75),
                Some(f64::from_bits(1)),
                Some(1e-27),
                Some(f64::MAX),
            ] {
                let name = if fields == 0 {
                    "mention"
                } else {
                    "Étoile\0★"
                };
                let mut atom = AtomStyle::default();
                if fields & 1 != 0 {
                    atom.padding = Some("1px".into());
                }
                if fields & 2 != 0 {
                    atom.icon_size = Some("2em".into());
                }
                if fields & 4 != 0 {
                    atom.gap = Some("3px".into());
                }
                atom.border_style = (style != 0).then_some((style == 2, Span::default()));
                atom.border_width = width.map(|w| (w, span));
                let mut input = vec![fields, style, u8::from(width.is_some())];
                input.extend(width.unwrap_or(0.0).to_le_bytes());
                let mut row = Map::new();
                let mut data = vec![];
                let code = match atom.finish(name, &mut row) {
                    Ok(()) => {
                        let mut mask = 0u8;
                        for (i, (key, value)) in
                            [("padding", "1px"), ("iconSize", "2em"), ("gap", "3px")]
                                .iter()
                                .enumerate()
                        {
                            if let Some(v) = row.get(*key) {
                                assert_eq!(v.as_str(), Some(*value));
                                mask |= 1 << i;
                            }
                        }
                        if let Some(w) = row.get("border") {
                            mask |= 8;
                            data.extend(w.as_f64().unwrap().to_le_bytes());
                        }
                        data.push(mask);
                        1
                    }
                    Err(e) => {
                        assert_eq!(e.span, span);
                        data.extend(format!("{}\0{}", e.id, e.message).as_bytes());
                        2
                    }
                };
                emit("atom_finish", name, &input, code, &data);
            }
        }
    }
}
