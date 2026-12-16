// Cargo needs Rust constants. Only the quoting and tuple syntax are Rust.
mod k {
    include!(env!("VOCAB_ABI"));
}
fn read(f: impl FnOnce(&mut [u8]) -> u32) -> Option<String> {
    let mut buf = vec![0; 65536];
    let n = f(&mut buf);
    if n == u32::MAX {
        return None;
    }
    assert!(n as usize <= buf.len());
    buf.truncate(n as usize);
    Some(String::from_utf8(buf).unwrap())
}

fn main() {
    let input = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    for (name, key) in [
        ("tag", "TAG"),
        ("attr", "ATTR"),
        ("renamed", "RENAMED"),
        ("html_tag", "HTML"),
    ] {
        let scan = read(|dst| {
            let status = k::cl_vocab_build_scan(&input, name.as_bytes(), dst).unwrap();
            if status >> 32 != 0 {
                panic!(
                    "contract/lower/src/tags.rs:{}: {name} scanner refusal {}",
                    status >> 32,
                    status & 0xffff_ffff
                );
            }
            u32::try_from(status & 0xffff_ffff).unwrap()
        })
        .unwrap();
        let names: Vec<_> = scan.split_terminator('\0').collect();
        println!(
            "/// Matched spellings for {name}.\npub const {key}_CANDIDATES: &[&str] = &{names:?};"
        );
    }
    let mut hints = Vec::new();
    while let Some(item) =
        read(|dst| k::cl_vocab_build_image_hint(u32::try_from(hints.len()).unwrap(), dst).unwrap())
    {
        let (name, id) = item.split_once('\0').unwrap();
        hints.push((name.to_owned(), id.parse::<u16>().unwrap()));
    }
    println!("pub(crate) const IMAGE_HINTS: &[(&str, u16)] = &{hints:?};");
    let mut defaults = vec![];
    let mut hosts = vec![];
    for row in 0.. {
        let Some(field) = read(|dst| k::cl_vocab_build_field(row, dst).unwrap()) else {
            break;
        };
        if let Some(value) = read(|dst| k::cl_vocab_build_default(row, dst).unwrap()) {
            defaults.push((field.clone(), value));
        }
        for index in 0.. {
            let Some(item) = read(|dst| k::cl_vocab_style_hosts(row, index, dst).unwrap()) else {
                break;
            };
            let (host, rest) = item.split_once('\0').unwrap();
            let (on, tail) = rest.split_once('\0').unwrap();
            hosts.push((
                field.clone(),
                host.to_owned(),
                on.to_owned(),
                tail.as_bytes()[0] != 0,
                tail[1..].to_owned(),
            ));
        }
    }
    println!(
        "/// Defaults by kernel field.\npub const STYLE_DEFAULTS: &[(&str, &str)] = &{defaults:?};"
    );
    println!("/// Host entries by kernel field.\npub const STYLE_HOSTS: &[(&str, &str, &str, bool, &str)] = &{hosts:?};");
}
