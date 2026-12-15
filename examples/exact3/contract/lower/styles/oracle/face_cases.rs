use super::*;
use exact_kernel_style::style::theme::typeface;
use exact_plan::StacksId;
use std::collections::BTreeMap;
include!("face_types.rs");
include!("face_body.rs");
include!("face_data.rs");

pub fn run() {
    let regular = DeclaredFont {
        stack: StacksId(0),
        faces: vec![(599, false)],
    };
    let bold = DeclaredFont {
        stack: StacksId(1),
        faces: vec![(400, false), (600, true)],
    };
    let empty = DeclaredFont {
        stack: StacksId(2),
        faces: vec![],
    };
    let declared = BTreeMap::from([
        ("Aa".into(), regular.clone()),
        ("aa".into(), bold.clone()),
        ("B, B".into(), bold.clone()),
        ("serif".into(), empty.clone()),
        ("Écho".into(), empty.clone()),
        ("".into(), empty.clone()),
    ]);
    let name = "type.h1";
    for italic in [None, Some(true), Some(false)] {
        let font = [
            FontUse {
                font: bold.clone(),
                italic: None,
            },
            FontUse {
                font: regular.clone(),
                italic,
            },
            FontUse {
                font: bold.clone(),
                italic: Some(true),
            },
        ];
        for count in 0..=font.len() {
            let font = &font[..count];
            let data = face_data(font, &declared);
            for prefix in [
                "",
                "invalid ",
                "italic ",
                "599 ",
                "+600 ",
                "65535 italic ",
                "0 ",
                "400 ",
                "italic 700 ",
            ] {
                for family in [
                    "",
                    " Aa",
                    " aA",
                    " serif",
                    " 'serif'",
                    " \"b, B\"",
                    " serif, Aa, 'B, B'",
                    " 'B, B', AA",
                    " Aa,",
                    " ''",
                    " Écho",
                    " écho",
                    " 'B, B",
                    "\u{85}Aa\u{2003}",
                ] {
                    let text = format!("  {prefix}12px/1.1{family}");
                    let mut input = (text.len() as u32).to_le_bytes().to_vec();
                    input.extend(text.as_bytes());
                    input.extend(&data);
                    let result = bundled_faces(name, &text, font, &declared, Span::default());
                    let output = result
                        .err()
                        .map(|e| format!("{}\0{}", e.id, e.message))
                        .unwrap_or_default();
                    emit(
                        "faces",
                        name,
                        &input,
                        output.len() as u64,
                        output.as_bytes(),
                    );
                }
            }
        }
    }
}
