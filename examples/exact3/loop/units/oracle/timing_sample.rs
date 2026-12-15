fn lo_time_sample(seed: &mut u64, n: usize) -> Unit {
    use crate::hourly::timings::DATA;
    let mut draw = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        *seed ^ (*seed >> 33)
    };
    let mut unit = Unit {
        id: format!("row / № {}", n % 8),
        ..Default::default()
    };
    let tokens = [
        "", " ", "\n", "\t", "\r", "#", " #", "\\", "\\\n", "\\x", "'", "\"", "$", "*", "/", "./",
        "-", "=", "\0", "é", "🦀", "\u{b}", "_", ":", "x", "\u{c}", ";", "../", "\x60",
    ];
    for _ in 0..draw() % 4 {
        let item = DATA[draw() as usize % 4];
        unit.paths.push(match draw() % 10 {
            0 => format!("./{item}"),
            1 => item.replace('/', "//"),
            2 => item.replace('/', "/./"),
            3 => format!("/{item}"),
            4 => format!("{item}/."),
            5 => format!("{item}/"),
            6 => format!("..//{item}"),
            7 => format!(".//{item}"),
            _ => item.into(),
        });
    }
    for i in 0..n % 6 {
        let mut word = String::new();
        for _ in 0..draw() % 5 {
            word.push_str(tokens[draw() as usize % tokens.len()]);
        }
        let item = DATA[draw() as usize % 4];
        word.push_str(&match draw() % 10 {
            0 => item.replace('/', "//"),
            1 => item.replace('/', "/./"),
            2 => item.replace('.', "'.").replace("jsonl", "'jsonl"),
            3 => item.replace('/', "\\/"),
            4 => item.replace("loop", "lo''op"),
            5 => item.replace("loop", "lo\\\nop"),
            6 => item.replace("re", "r''e"),
            _ => item.into(),
        });
        for _ in 0..draw() % 4 {
            word.push_str(tokens[draw() as usize % tokens.len()]);
        }
        if draw() % 4 == 0 {
            word.push(' ');
            word.push_str(DATA[draw() as usize % 4]);
        }
        match i {
            0 => unit.check = word,
            1 => unit.prepare = Some(word),
            2 => unit.build_prepare = Some(word),
            3 => unit.tool_build = Some(word),
            _ => unit.requires.push(word),
        }
    }
    unit
}
