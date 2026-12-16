use candidate::Store as _;
use exact_game_durable as original;
use original::Store as _;

fn main() {
    probe!(
        laser_gdur_valid_name,
        original::valid_name("a").is_ok(),
        candidate::valid_name("a").is_ok()
    );
    probe!(
        laser_gdur_code_index,
        original::Refusal::Fault.code(),
        candidate::Refusal::Fault.code()
    );
    probe!(
        laser_gdur_format,
        original::Refusal::Name.to_string(),
        candidate::Refusal::Name.to_string()
    );
    let mut a = original::FaultStore::default();
    let mut b = candidate::FaultStore::default();

    probe!(
        laser_gdur_plan,
        a.put("a", b"x").is_ok(),
        b.put("a", b"x").is_ok()
    );
    probe!(
        laser_gdur_inspect,
        format!("{:?} {a:?}", original::FaultStore::default()),
        format!("{:?} {b:?}", candidate::FaultStore::default())
    );
    probe!(laser_gdur_inspect, format!("{a:?}"), format!("{b:?}"));
    probe!(
        laser_gdur_action,
        a.put("z", &[0, 255]).is_ok(),
        b.put("z", &[0, 255]).is_ok()
    );
    probe!(
        laser_gdur_action,
        a.put_page("q", b"").is_ok(),
        b.put_page("q", b"").is_ok()
    );
    probe!(
        laser_gdur_fetch,
        format!("{:?}", a.get("z")),
        format!("{:?}", b.get("z"))
    );
    probe!(
        laser_gdur_fetch,
        format!("{:?}", a.names()),
        format!("{:?}", b.names())
    );
    probe!(laser_gdur_action, a.drop("q").is_ok(), b.drop("q").is_ok());
    probe!(
        laser_gdur_duplicate,
        format!("{:?}", a.clone()),
        format!("{:?}", b.clone())
    );
    probe!(
        laser_gdur_duplicate,
        format!("{:?}", a.reopen()),
        format!("{:?}", b.reopen())
    );
    macro_rules! schedule {
        ($m:ident, $s:ident, $step:ident, $seed:ident) => {{
            let t = $s
                .clone()
                .stopping_on_call($m::Step::$step, usize::MAX)
                .seeded($m::Seeded::$seed);
            let single = t.clone().stopping($m::Step::$step);
            format!("{t:#?} {single:x?} {t:X?} {:?}", t.reopen())
        }};
    }
    macro_rules! compare {
        ($step:ident, $seed:ident) => {
            probe!(
                laser_gdur_action,
                schedule!(original, a, $step, $seed),
                schedule!(candidate, b, $step, $seed)
            );
        };
    }
    compare!(ParentDirectoryFlush, WriteInPlace);
    compare!(TemporaryWrite, DoneAtWrite);
    compare!(FileFlush, CommitButError);
    compare!(Rename, WriteInPlace);
    compare!(DirectoryFlush, DoneAtWrite);
    compare!(TransactionComplete, CommitButError);
    compare!(Drop, CommitButError);
    let mut rng = Generator(0x4ab3);
    let mut count = 0;
    for i in 0..1_000_000 {
        let len = rng.pick(&[0, 1, 2, 3, 8, 63, 64, 65, 80]);
        let mut name = "a".repeat(len);
        if len > 0 {
            let j = rng.next() % len;
            let ch = if i % 3 == 0 {
                (rng.next() % 128) as u8 as char
            } else {
                rng.pick(&['é', '\0', '\n', '\u{10ffff}', '.', '_', '-', '0', 'Z'])
            };
            name.replace_range(j..j + 1, &ch.to_string());
        }
        assert_eq!(
            original::valid_name(&name).is_ok(),
            candidate::valid_name(&name).is_ok(),
            "case {i} {name:?}"
        );
        let size = rng.next();
        assert_eq!(
            original::Refusal::Quota { size }.to_string(),
            candidate::Refusal::Quota { size }.to_string(),
            "case {i} {size}"
        );
        count += 1;
    }
    println!("generated valid_name {count}");
    println!("generated quota_display {count}");
}
