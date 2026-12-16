use exact_game_core::*;
#[derive(Clone, Copy, Data)]
struct Style(u32);
authored! { Listed {params:[],tables:[],looks:[Style => &["clear","a","b"]]} }
fn check(v: &[u8], expected: u64) {
    match LookPart::decode(v) {
        Ok(p) => {
            #[cfg(content_adapter)]
            let result = p.read_style::<Listed, Style>(expected, Style);
            #[cfg(not(content_adapter))]
            let result = p.read::<Listed>(expected);
            if let Err(e) = &result { report(e); }
            let code = result.as_ref().err().map_or("0", |e| &e.data.code);
            let decoded = result.map(|rows| rows.work().1).unwrap_or_default();
            println!(
                "part {} {expected} {} {code} {decoded}",
                super::hex(v),
                p.digest()
            );
        }
        Err(e) => {
            use data::DecodeError::*;
            let (code, at) = match e {
                End { at } => (2, at),
                Invalid { at, what } => (
                    match what {
                        "a count within the bytes" => 3,
                        "a length within the bytes" => 4,
                        "UTF-8" => 5,
                        "the end of the value" => 7,
                        _ => panic!("{what}"),
                    },
                    at,
                ),
                _ => panic!("{e}"),
            };
            println!("malformed {} {code} {at}", super::hex(v));
        }
    }
}
fn part(rows: &[(u64, u64, Vec<u8>, &str)]) -> Vec<u8> {
    let mut v = 7u64.to_le_bytes().to_vec();
    v.extend(0u64.to_le_bytes());
    v.extend((rows.len() as u32).to_le_bytes());
    for (row, key, value, s) in rows {
        v.extend(row.to_le_bytes());
        v.extend(key.to_le_bytes());
        v.extend(data::encode(value));
        v.extend(data::encode(&s.to_string()));
    }
    let digest = LookPart::decode(&v).unwrap().digest();
    v[8..16].copy_from_slice(&digest.to_le_bytes());
    v
}
pub fn harvest() {
    let id = data::fnv1a(b"Style");
    let row = |s: &'static str| (id, data::fnv1a(s.as_bytes()), data::encode(&17u32), s);
    let mut rows = [row("a"), row("b")];
    rows.sort_by_key(|r| r.1);
    let mut good = part(&rows);
    let part_error = LookPart::decode(&good).unwrap().read::<Twice>(7).err().unwrap();
    report(&part_error);
    check(&part(&[]), 7);
    check(&good, 7);
    check(&good, 8);
    rows.reverse();
    check(&part(&rows), 7);
    check(&part(&[row("a"), row("a")]), 7);
    for bad in [
        (0, rows[0].1, rows[0].2.clone(), rows[0].3),
        (id, 0, vec![1, 2, 3, 4], "a"),
        (id, data::fnv1a(b"a"), vec![1], "a"),
    ] {
        check(&part(&[bad]), 7);
    }
    for i in 0..good.len() {
        check(&good[..i], 7);
    }
    good[8] ^= 1;
    check(&good, 7);
    good.push(1);
    check(&good, 7);
    let mut v = part(&[row("a")]);
    *v.last_mut().unwrap() = 255;
    check(&v, 7);
}

fn report(error: &data::refusal::Fragment) {
    super::look_error(error);
}
struct Twice;
impl authoring::Authored for Twice {
    fn list(to: &mut impl authoring::Listing) {
        to.looks::<Style>();
        to.looks::<Style>();
    }
}
