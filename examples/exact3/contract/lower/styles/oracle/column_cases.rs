use super::*;

fn check(name: &str, text: &str) {
    let span = Span::point(4, 11);
    let result = if name == "columns" {
        columns(text, span).map(Vec::from)
    } else {
        columns_longhand(name, text, span).map(|row| vec![row])
    };
    let mut bytes = vec![];
    let status = match result {
        Ok(rows) => {
            for row in rows {
                assert_eq!(row.span(), span);
                match row {
                    Expr::Str(word, _) => {
                        bytes.push(1);
                        bytes.extend((word.len() as u32).to_le_bytes());
                        bytes.extend(word.as_bytes());
                    }
                    Expr::Number(n, _) => {
                        bytes.push(2);
                        bytes.extend(n.to_le_bytes());
                    }
                    _ => unreachable!(),
                }
            }
            0
        }
        Err(e) => {
            assert_eq!(e.span, span);
            bytes = format!("{}\0{}", e.id, e.message).into_bytes();
            1u64 << 32
        }
    };
    emit(
        if name == "columns" {
            "columns"
        } else {
            "column_long"
        },
        name,
        text.as_bytes(),
        status | bytes.len() as u64,
        &bytes,
    );
}

pub fn run() {
    for name in ["columns", "column-count", "column-rule-width"] {
        for text in [
            "",
            "\t",
            "auto",
            "AUTO",
            "1",
            "0",
            "00",
            "+",
            "-",
            "++1",
            "+0",
            "+001",
            "-0",
            "-0px",
            "-1px",
            "1px",
            "0.1px",
            "3.4",
            "0.125e2px",
            "1e-300",
            "1e999",
            "0x2",
            "10%",
            "1pt",
            "12PX",
            "65534",
            "65535",
            "65536",
            "00000000000000000000000000000000000000000001",
            "+65535",
            "+65536",
            "9999999999999999999999999999999999999999",
            "NaN",
            "-inf",
            "Infinity",
            "thin",
            "medium",
            "thick",
            " thick ",
            "\u{2003}auto\t",
            "\u{a0}3",
            "calc(2 + 3)",
            "\0\n",
            "1.",
            ".5",
            "1.e3",
            "+.25",
            "+.25px",
            "-5e-324px",
        ] {
            check(name, text);
        }
    }
    for a in [
        "auto", "1", "2", "0", "10px", "2em", "00", "20%", "65536", "(a b)", "+4",
    ] {
        for b in [
            "auto",
            "0",
            "2",
            "-4px",
            "1px",
            "20%",
            "65535",
            "A",
            "calc(1 2)",
        ] {
            check("columns", &format!("{a}\t {b}"));
            check("columns", &format!("auto {a} {b}"));
            check("columns", &format!("auto auto {a} {b}"));
        }
    }
}
