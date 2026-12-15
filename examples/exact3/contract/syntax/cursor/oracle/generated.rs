use std::fmt::Write;

fn draw(state: &mut u32) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state as usize
}
fn choose<'a>(state: &mut u32, parts: &[&'a str]) -> &'a str {
    parts[draw(state) % parts.len()]
}
fn sample(i: usize, seed: &mut u32, src: &mut String) {
    src.clear();
    if i < 256 {
        src.push(char::from(i as u8));
        return;
    }
    let id = draw(seed);
    let name = choose(
        seed,
        &["App", "Window", "X", "if", "some", "A", "view", "N", ""],
    );
    let unit = choose(seed, &["px", "%", "ms", "s", "em", "foo", "", ""]);
    let n = draw(seed) % 200;
    let value = choose(
        seed,
        &[
            "true", "none", "'", "3e-4", "a.b", "(1 + 3)", "\"β\"", "0", "[1, 2]", "1e999",
        ],
    );
    match i%12 {
        0 => write!(src,"component {name}\n  state x = {value}\n  view\n    text \"{id}\"\n"),
        1 => write!(src,"component A\n  view\n    row\n      text \"hi\" width={n}{unit}\n"),
        2 => write!(src,"shape {name}\n  n: number\n  v: string\n// {id}\n"),
        3 => write!(src,"component {name}\n  derive a = {value} ?? {n}\n  view\n    input min=-{n}{unit}\n"),
        4 => write!(src,"// {id}\n/- component {name}\n  view\n    text \"str\\n\"\n"),
        5 => write!(src,"component A\n  view\n    text \"hé🙂\" apple.title=\"{id}\"\n"),
        6 => write!(src,"component A\n  view\n    if {value}\n      text \"{n}\"\n    else\n      text \"{name}\"\n"),
        7 => write!(src,"component A\n  view\n    text \"{name}\" margin={n}{unit} width={n}\n"),
        8 => write!(src,"after \"flip\" \"{id}\":\n  expect state open == not old\n"),
        9 => write!(src,"component {name} {{\n  view {{\n    text \"{id}\"\n  }}\n}}\n"),
        _ => {
            for _ in 0..(1+draw(seed)%16) {
                src.push_str(choose(seed,&["{","}","[","]","(",")","//","//\n","/-","#ace","?","0ms","-","=","\\","\"","\x60","$\x7b","x","🙂","\r","\n","\t"," ","\0"]));
            }
            Ok(())
        }
    }.unwrap();
    if i % 16384 == 0 {
        src.push_str(&"  // repeat\n".repeat(256));
    }
    if i % 7 == 0 {
        *src = src.replace('\n', "\r\n");
    }
    if i % 11 == 0 {
        let until = draw(seed) % (src.len() + 1);
        let mut cut = until;
        while !src.is_char_boundary(cut) {
            cut -= 1;
        }
        src.truncate(cut);
    }
}

fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut state = 0x5ca1_ab1e;
    let mut src = String::new();
    let mut refused = 0;
    let mut leaves = 0;
    let mut nodes = 0;
    let mut left = String::new();
    let mut right = String::new();
    for i in 0..count {
        sample(i, &mut state, &mut src);
        if i % 10000 == 0 {
            eprintln!("case {i}");
        }
        let wrapper = format!("if flag\n  {src}");
        let slipped = if i % 3 == 0 { "" } else { src.as_str() };
        let offset = draw(&mut state) % (src.len() + 2);
        let source_id = draw(&mut state) as u32;
        macro_rules! observe {
            ($lib:ident,$buf:ident) => {{
                $buf.clear();
                let tokens = $lib::lex_cst(&src);
                let tree = $lib::parse_cst(&src);
                let at = tree
                    .node_at(offset)
                    .map(|node| (&node.address, node.start, node.end));
                let report = $lib::measure_edit_geometry(&src, &wrapper, slipped);
                let file = $lib::parse_source_partial(&src, source_id);
                write!($buf, "{tokens:?}\n{tree:?}\n{at:?}\n{report:?}\n{file:?}").unwrap();
                (
                    tokens.len(),
                    tree.node_count(),
                    tree.token_count(),
                    tree.text(),
                    tree.is_balanced(),
                    file.is_err(),
                )
            }};
        }
        let a = observe!(original, left);
        let b = observe!(installed, right);
        if a != b || left != right {
            let at = left
                .bytes()
                .zip(right.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(left.len().min(right.len()));
            let near = |text: &str| {
                String::from_utf8_lossy(
                    &text.as_bytes()[at.saturating_sub(100)..text.len().min(at + 150)],
                )
                .into_owned()
            };
            panic!(
                "case {i} source={src:?} source_id={source_id} offset={offset} at {at} stock={a:?} {:?} installed={b:?} {:?}",
                near(&left),
                near(&right)
            );
        }
        leaves += a.0;
        nodes += a.1;
        refused += usize::from(a.5);
    }
    println!(
        "{count} CST and partial parse comparisons, {leaves} leaves, {nodes} nodes, {refused} refusals"
    );
}
