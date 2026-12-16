// Differential for the live parser, index and span projection. The grammar
// allocates in the same four loans on every iteration, including after errors.
use crate::k;
use exact_forma::EditNames;

pub fn compare(roles: &[u8]) {
    let vocab = contract_lower::forma_vocab();
    let mut seed = 0x70b5_u64;
    let (mut tape, mut heads, mut rows) = ([0; 2048], [0; 7], [0; 64]);
    let (mut lines, mut words, mut tmp) = ([0; 64], [0; 512], [0; 512]);
    let (mut valid, mut invalid, mut found) = (0, 0, 0);
    for byte in 0..=255u8 {
        let bytes = [b'x', byte, b'\n'];
        assert_eq!(
            k::ses_jobs_lines(&bytes).unwrap() != u64::MAX,
            std::str::from_utf8(&bytes).is_ok()
        );
    }
    while valid < 1_000_000 {
        assert!(invalid < 1_000_000);
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n = seed >> 32;
        let key = format!("t{n}");
        let prefix = if n & 1 == 0 { "\n" } else { "\r\n" };
        let comment = if n & 2 == 0 { " // c" } else { "" };
        let second = if n & 4 == 0 {
            "  other = #334455\n"
        } else {
            ""
        };
        let text = if n % 31 == 0 {
            format!("forma scrub\n\ttheme\n  {key} = \u{1}\n")
        } else {
            format!("forma scrub{prefix}\ndials\n  dial1: length = inherit\n\ntheme\n  {key} = #112233{comment}{prefix}{second}")
        };
        let src = text.as_bytes();
        let count = k::ses_jobs_lines(src).unwrap();
        assert!(count <= 10, "{text:?}");
        let actual = k::ses_jobs_parse(src, &mut lines, &mut words, &mut tmp, &mut tape).unwrap();
        let expected = EditNames::parse(&text, &vocab);
        assert_eq!(actual >> 32, u64::from(expected.is_err()), "{text:?}");
        let Ok(index) = expected else {
            invalid += 1;
            continue;
        };
        let t = &tape[..actual as usize];
        let used = k::ses_jobs_index(t, roles, &mut heads, &mut rows).unwrap();
        assert!(used <= 8, "{text:?}");
        let q = match (n >> 3) % 9 {
            0 => format!("token:{key}"),
            1 => "dial:dial1".into(),
            2 => format!("dial:{key}"),
            3 => "other".into(),
            4 => "".into(),
            5 => "\n".into(),
            6 => "dial1".into(),
            7 => "未知".into(),
            _ => key,
        };
        let mut span = [0; 3];
        let hit = k::ses_jobs_resolve(
            t,
            roles,
            q.as_bytes(),
            &heads,
            &rows[..8 * used as usize],
            &mut span,
        )
        .unwrap();
        let expected = index.resolve(&q).ok().map(|d| {
            let at = &d.name;
            [at.line, at.col, at.col + at.value.len() as u32]
        });
        assert_eq!(hit.then_some(span), expected, "{text:?} {q:?}");
        if hit {
            found += 1;
        }
        valid += 1;
    }
    assert!(invalid > 0 && found > 0 && found < valid);
    println!("{valid} {invalid} {found}");
}
