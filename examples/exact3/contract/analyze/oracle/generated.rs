// chord_codes accepts a Rust &str. Include scalar boundaries and every
// ASCII byte. Invalid UTF-8 is only representable at the wire boundary.
use super::ca;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

pub fn run(compare: bool) {
    let path = std::path::PathBuf::from(std::env::var_os("TMPDIR").unwrap()).join("chords.txt");
    let mut input = compare.then(|| BufReader::new(File::open(&path).unwrap()));
    let mut output = (!compare).then(|| BufWriter::new(File::create(&path).unwrap()));
    let mut seed = 0xa3ca7b19u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let modifiers = [
        "Meta", "Control", "Alt", "Shift", "Meta", "Control", "Alt", "Shift", "", "", "Ctrl",
        "alt", " ", "Shift\n", "métà",
    ];
    let keys = [
        "",
        " ",
        "+",
        "++",
        "Plus",
        "Space",
        "Escape",
        "Delete",
        "Insert",
        "ArrowUp",
        "Home",
        "End",
        "Enter",
        "Tab",
        "Backspace",
        "PageUp",
        "PageDown",
        "F0",
        "F1",
        "F035",
        "F35",
        "F36",
        "F255",
        "F256",
        "F000000000000000000000035",
        "NumpadDivide",
        "\0",
        "\u{10ffff}",
        "\u{2028}",
        "💡",
    ];
    let mut expected = String::new();
    let mut count = 0usize;
    for i in 0..1_000_000 {
        let mut chord = String::new();
        let depth = if i % 10007 == 0 { 300 } else { next() % 7 };
        for _ in 0..depth {
            chord.push_str(modifiers[next() % modifiers.len()]);
            chord.push('+');
        }
        match i % 6 {
            0 => chord.push(char::from((next() % 256) as u8)),
            1 => chord.push_str(&format!("F{:0width$}", next() % 300, width = next() % 9)),
            2 => chord.push(char::from_u32((next() % 0x110000) as u32).unwrap_or('\u{fffd}')),
            3 => chord.push_str(&"+".repeat(next() % 9)),
            _ => chord.push_str(keys[next() % keys.len()]),
        }
        let answer = ca::chord_codes(&chord);
        let line = format!("{chord:?} {answer:?}\n");
        if let Some(reader) = &mut input {
            expected.clear();
            reader.read_line(&mut expected).unwrap();
            assert_eq!(line, expected, "generated chord {i}, input {chord:?}");
        } else {
            output.as_mut().unwrap().write_all(line.as_bytes()).unwrap();
        }
        count += 1;
    }
    if let Some(mut writer) = output {
        writer.flush().unwrap()
    }
    if let Some(mut reader) = input {
        assert!(reader.fill_buf().unwrap().is_empty())
    }
    println!("{count} generated chords");
}

// Use checked components and vary the actual source word after parsing.
// This includes control bytes and quotes that a source literal might reject.
pub fn urls(compare: bool) {
    use contract_syntax::{parse, SourceWord};
    let path = std::path::PathBuf::from(std::env::var_os("TMPDIR").unwrap()).join("urls.txt");
    let mut input = compare.then(|| BufReader::new(File::open(&path).unwrap()));
    let mut output = (!compare).then(|| BufWriter::new(File::create(&path).unwrap()));
    let mut f=parse("app App uses [http(\"https://example.com\"), http(\"http://x:80\"), http(\"https://n\0ul\")]\nsource s() as shape number\n  url \"https://example.com\"\ncomponent App\n  view\n    text \"ok\"\n").unwrap();
    let ck = contract_types::check(&f, |_| false).unwrap();
    let mut types = ck.types;
    let mut expanded = ck.expanded;
    let mut seed = 0xa0935d21u32;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    let schemes = [
        "https", "http", "Https", "HTTP", "https", "http", "file", "x\0y", "", "httPs", "a b", "é",
    ];
    let hosts = [
        "example.com",
        "EXAMPLE.COM",
        "x",
        "n\0ul",
        "",
        "{host}",
        "host ",
        "ab\\c",
        "a@x",
        "x\n",
        "\t",
        "x\u{2028}",
        "ß",
        "例.漢",
        "[::1]",
        "a:b:c",
        "a#x",
        "x\0",
        "a\0b\0c",
        "x\"",
    ];
    let ports = [
        "",
        ":80",
        ":443",
        ":65535",
        ":65536",
        ":",
        ":0",
        ":\0",
        ":080",
        ":00443",
        ":42949672960",
    ];
    let paths = [
        "",
        "/x",
        "?key={id}",
        "#f",
        "/x\0y",
        "/{id}",
        "{tail}",
        "//?",
        "/☀",
    ];
    let mut expected = String::new();
    let (mut count, mut nul, mut allowed) = (0, 0, 0);
    for i in 0..1_000_000 {
        let scheme = schemes[next(schemes.len())];
        let host = hosts[next(hosts.len())];
        let port = ports[next(ports.len())];
        let suffix = paths[next(paths.len())];
        let url = match i % 32 {
            0 => format!("{scheme}{host}{port}{suffix}"),
            1 => format!("https://ex{}ample.com{suffix}", char::from((i / 32) as u8)),
            2 => format!(
                "https://{}{}",
                char::from_u32(next(0x110000) as u32).unwrap_or('\u{fffd}'),
                suffix
            ),
            3 => format!("https://EXAMPLE.COM:443/{i}"),
            4 => format!("https://N\0UL/{i}"),
            5 => format!("http://x:80/{i}"),
            _ => format!("{scheme}://{host}{port}{suffix}"),
        };
        if url.contains('\0') {
            nul += 1
        }
        f.sources[0].lines[0].words[0] = if i % 2 == 0 {
            SourceWord::Quoted(url)
        } else {
            SourceWord::Bare(url)
        };
        let ck = contract_types::Checked {
            file: &f,
            types,
            expanded,
        };
        let result = ca::check_all(&ck).err().unwrap_or_default();
        let first = ca::check(&ck).err();
        let word = &f.sources[0].lines[0].words[0];
        assert_eq!(first.as_ref(), result.first(), "check at {i} {word:?}");
        if result.is_empty() {
            allowed += 1
        }
        let line = format!("{result:?}\n");
        if let Some(reader) = &mut input {
            expected.clear();
            reader.read_line(&mut expected).unwrap();
            assert_eq!(line, expected, "URL {i} {word:?}");
        } else {
            output.as_mut().unwrap().write_all(line.as_bytes()).unwrap();
        }
        (types, expanded) = (ck.types, ck.expanded);
        count += 1;
    }
    if let Some(mut writer) = output {
        writer.flush().unwrap()
    }
    if let Some(mut reader) = input {
        assert!(reader.fill_buf().unwrap().is_empty())
    }
    assert!(nul > 0 && allowed > 0 && allowed < count);
    println!("{count} generated URLs, {nul} with NUL, {allowed} permitted");
}

pub fn spans() {
    for (n, widget) in [(5000, "button"), (15000, "text")] {
        let body = format!("    {widget} \"ok\"\n").repeat(n);
        let f = contract_syntax::parse(&format!("component App\n  view\n{body}")).unwrap();
        let ck = contract_types::check(&f, |_| false).unwrap();
        let start = std::time::Instant::now();
        assert!(ca::check_all(&ck).is_ok());
        assert!(ca::check(&ck).is_ok());
        assert!(ca::warnings(&ck).is_empty());
        assert!(ca::check_windows_shortcuts(&f).is_empty());
        assert!(ca::resource_clock_warnings(&f).is_empty());
        eprintln!("{n} {widget} nodes in {:?}", start.elapsed());
        let d = super::Doc::checked(&ck);
        assert!(d.spans.len() >= n);
        println!("{n} {widget} nodes, {} distinct spans", d.spans.len());
    }
}
