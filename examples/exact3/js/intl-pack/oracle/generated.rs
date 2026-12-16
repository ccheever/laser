use exact_js_intl_pack::*;
include!("locale_cases.inc");
mod port {
    pub mod k {
        include!(env!("K_ABI"));
    }
    include!("pack.inc");
}
fn compare(i: u32, tags: &[&str], cal: &[&str]) -> bool {
    let locales = Some(tags);
    let calendars = Some(cal);
    let a = pack_base(&PackFilter { locales, calendars });
    let b = port::pack_base(&port::PackFilter { locales, calendars });
    let c = pack_collator(locales);
    let d = port::pack_collator(locales);
    for (name, x, y) in [("pack_base", &a, &b), ("pack_collator", &c, &d)] {
        assert!(
            x == y,
            "{name} #{i} {tags:?} {cal:?} expected {:?}, actual {:?}",
            x.as_ref().map(Vec::len),
            y.as_ref().map(Vec::len)
        );
    }
    a.is_ok()
}
fn main() {
    let mut seed = 0x9aca814;
    let (mut parsed, mut successes, mut calls, mut accepted) = (0, 0, 0, 0);
    let mut batch = Vec::new();
    let mut keep = [0; 1024];
    let calendars = [
        "gregory",
        "buddhist",
        "chinese",
        "coptic",
        "dangi",
        "ethiopian",
        "hebrew",
        "indian",
        "islamic",
        "japanese",
        "persian",
        "roc",
    ];
    let mut checked = 0;
    let mut extra_seed = 0xedc0ffee;
    let mut grammar = Grammar(0x1dea5eedc0ffee);
    let mut key_seed = 0x7d09e0a1;
    for i in 0..2_000_000 + BCP_CASES + KEY_CASES {
        checked += 1;
        let tag = if i < 1_000_000 {
            tag_case(i, &mut seed)
        } else if i < 2_000_000 {
            extension_case(&mut extra_seed)
        } else if i < 2_000_000 + BCP_CASES {
            grammar.case(i - 2_000_000)
        } else {
            key_case(&mut key_seed)
        };
        let reference = tag
            .parse::<icu_locale_core::Locale>()
            .map(|_| ())
            .map_err(|e| format!("invalid app.json locale `{tag}`: {e}"));
        let err = port::k::jp_add(tag.as_bytes(), &mut keep).unwrap();
        let actual = if err == 0 {
            Ok(())
        } else {
            let mut msg = vec![0; tag.len() + 96];
            let n = port::k::jp_locale_error(false, tag.as_bytes(), err, &mut msg).unwrap();
            msg.truncate(n as usize);
            Err(String::from_utf8(msg).unwrap())
        };
        assert_eq!(reference, actual, "locale {i} {tag:?}");
        if reference.is_ok() {
            parsed += 1;
            batch.push(tag.clone());
        }
        let mut cal = choose(&mut seed, &calendars).to_string();
        match i % 5 {
            1 => cal.make_ascii_uppercase(),
            2 => cal += "\0",
            3 => cal = "hijri".into(),
            4 => cal = tag.clone(),
            _ => (),
        }
        let mask = calendars
            .iter()
            .position(|v| cal.eq_ignore_ascii_case(v))
            .map_or(if cal == "hijri" { 256 } else { 0 }, |n| 1u32 << n);
        assert_eq!(
            port::k::jp_select(0, cal.as_bytes()).unwrap(),
            mask,
            "calendar {i} {cal:?}"
        );
        let mut tags = vec![tag.as_str()];
        // Give the public functions both single failures and a valid prefix
        // followed by a failing tag. Successful filters are serialized in batches.
        if i % 2048 != 0 {
            tags.push(choose(
                &mut seed,
                &["bad!", "en-u", "en-!", "en--US", "en-u-ca-u-ca", ""],
            ));
        }
        if compare(i, &tags, &[&cal]) {
            successes += 1
        }
        calls += 1;
        if batch.len() >= 1024 || (i + 1) % 1_000_000 == 0 {
            let group: Vec<_> = batch.iter().map(String::as_str).collect();
            assert!(compare(i, &group, &[&cal]));
            accepted += group.len();
            successes += 1;
            calls += 1;
            batch.clear();
        }
    }
    for n in [65536, 65537, 131075] {
        let tag = format!("{}🦀", "a".repeat(n - 4));
        assert!(!compare(calls, &[&tag], &[]));
        calls += 1;
    }
    assert_eq!(accepted, parsed);
    println!("locale {checked} {parsed}");
    println!("pack_base {calls} {successes}");
    println!("pack_collator {calls} {successes}");
}
