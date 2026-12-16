// Project public syntax fields independently from the K document reader.
use std::io::{self, Read};

fn main() {
    let mut inputs = String::new();
    io::stdin().read_to_string(&mut inputs).unwrap();
    for src in inputs.split_terminator('\0') {
        match contract_syntax::parse_source(src, 47) {
            Ok(f) => println!(
                "0 {} {} {} {} {} {} {} {} {} {} {} {} {}",
                f.names.extents.len(),
                f.names.names.len(),
                f.names.sources.len(),
                f.names.margin_values.len(),
                f.uses.len(),
                f.fonts.len(),
                f.sounds.len(),
                f.timelines.len(),
                f.fns.len(),
                f.tests.len(),
                f.launch.len(),
                f.components.len(),
                u8::from(contract_syntax::parse_source_partial_raw(src, 47).unwrap() == f)
            ),
            Err(e) => {
                let s = e.span;
                println!(
                    "1 {} {} {} {} {} {}",
                    s.line,
                    s.col,
                    s.end_col,
                    s.source_id,
                    e.id,
                    e.message.replace('\n', "\\n")
                );
            }
        }
    }
}
