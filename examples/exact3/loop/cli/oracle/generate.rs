#[path = "cli.rs"]
mod k;
use serde_json::{json, Value};

fn port(args: &[String]) -> Result<Value, String> {
    let mut input = String::new();
    for a in args {
        input.push_str(a);
        input.push('\0');
    }
    let mut s = vec![0; 42 + args.len()];
    let mut reply = vec![];
    let view = |p: u64| &input[(p >> 32) as usize..][..p as u32 as usize];
    loop {
        let op = k::lo_cli_step(
            u32::from(!reply.is_empty()),
            1,
            input.as_bytes(),
            &mut s,
            &mut [],
            &reply,
        )
        .unwrap();
        if op == 0 {
            break;
        }
        reply = vec![s[1], 0, 0, s[2], s[3], 0];
        if op == 20 {
            reply[1] = Tier::parse(view(s[41]))? as u64;
        } else {
            assert_eq!(op, 3);
        }
    }
    if s[11] != 0 {
        let mut out = vec![0; input.len() + 1024];
        let len = k::lo_cli_reason(s[15] as u32, input.as_bytes(), s[19], s[40], &mut out).unwrap();
        out.truncate(len as usize);
        return Err(String::from_utf8(out).unwrap());
    }
    let val = |i: usize| (s[i] != u64::MAX).then(|| view(s[i]));
    let list = s[42..42 + s[39] as usize]
        .iter()
        .copied()
        .map(view)
        .collect::<Vec<_>>();
    let (root, cache, deny, base) = resolve(
        &input,
        &s,
        "/cwd".as_ref(),
        None,
        Some("cache".as_ref()),
        None,
    );
    let kind = s[17];
    Ok(match kind {
        7 => json!([7, (s[38] != 0).then_some(s[37])]),
        8 => json!([8, list, s[22] != 0]),
        9 => json!([9]),
        10 | 11 => json!([kind, list]),
        _ => json!([
            kind,
            root,
            cache,
            deny,
            base,
            val(27),
            val(28),
            val(29),
            val(30),
            val(31),
            val(32)
                .map(String::from)
                .or_else(|| val(33).map(|p| format!("file:{p}"))),
            s[20],
            s[21],
            s[22] != 0,
            s[34],
            s[35],
            list
        ]),
    })
}

fn trials() -> usize {
    std::env::var("CLI_TRIALS").map_or(1_000_000, |v| v.parse().unwrap())
}

fn main() {
    let mut fixed = vec![];
    for line in [
        "",
        "gate",
        "check",
        "gate check",
        "gate --budget-ms 0",
        "gate --unknown value",
        "check --root /nonexistent-exact-loop-fixture",
        "hourly --only missing-hourly-unit",
        "hourly --only",
        "hourly --only ",
        "gate measure measure-pass --check",
        "gate measure measure-pass",
        "gate selections",
        "gate measure measure-fail",
        "integrate",
        "hourly --cache cache",
        "hourly --no-prune --tier daily --cache cache",
        "hourly --no-prune --tier weekly --cache cache",
        "hourly --no-prune --tier hourly --cache cache",
        "hourly --tier all",
        "queue",
        "queue check",
        "queue submit b --admission",
        "queue check lane/a --admission",
        "queue check lane/ --message-file m --owner me --owner-override you --deny d",
        "queue submit b --message-file m --message msg --cache /a",
        "queue check b --message ",
        "gate check --summary --range a..b --deny /d",
        "gate --all --base zz --remeasure xx --deny d",
        "gate --build-budget-ms +1 --budget-ms 3600000",
        "gate --budget-ms 3600001",
        "gate --build-budget-ms -1",
        "gate --budget-ms 18446744073709551616",
        "gate --unknown",
        "hourly --tier hourly --tier daily",
        "hourly --only --cache",
        "hourly --prune-only",
        "hourly --no-prune --prune-only",
        "hourly --only a,b --only c",
        "hourly refresh-apple-trace x",
        "locks",
        "locks a b",
        "defects --id x",
        "selections x",
        "gate selections --margin-ms",
        "selections --margin-ms +",
        "selections --margin-ms 18446744073709551615",
        "selections --margin-ms 1 x",
        "measure --check x --check z",
        "bad --root .",
        "bad x y",
        "gate --\r\n\"\\δ v",
        "gate --tier hourly",
        "hourly --bad val",
        "gate --admission",
        "gate --budget-ms 1",
        "gate --budget-ms 3599999",
    ] {
        let args: Vec<_> = if line.is_empty() {
            vec![]
        } else {
            line.split(' ').map(String::from).collect()
        };
        let answer = stock(&args);
        assert_eq!(port(&args), answer, "{args:?}");
        let error = answer.as_ref().err().map(|reason| {
            let command = match args.first().map(String::as_str) {
                Some("hourly") => "scripts/hourly",
                Some("defects") => "exact-loop defects",
                _ => "scripts/gate",
            };
            json!({"schema":1,"passed":false,"failures":[{"unit":"operation","command":command,
                "reason":format!("check-failed: {reason}")}]})
            .to_string()
        });
        fixed.push(json!([args, answer, error]));
    }
    let mut quotes = vec![];
    for name in [
        "",
        "abc",
        "a$b",
        "a b",
        "^",
        "a'b",
        "a!^'$\"\\",
        "x\0",
        "δ",
        "a\\b",
        "a^b",
        "x=y",
        "+:@]_",
    ] {
        quotes.push(json!([name, shlex::try_quote(name).ok()]));
    }
    println!("{}", json!([fixed, quotes]));
    let measurements = measured();
    samples();
    responses();
    let mut seed = 48291273u64;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    let heads = [
        "gate",
        "gate check",
        "queue submit lane/δ",
        "queue check a",
        "hourly",
        "gate measure",
        "gate selections",
        "defects",
        "locks",
        "x",
        "check",
        "selections",
        "hourly refresh-apple-trace",
    ];
    let words = [
        "--margin-ms",
        "--build-budget-ms",
        "--budget-ms",
        "--deny",
        "--root",
        "--cache",
        "--all",
        "--summary",
        "--tier",
        "--only",
        "--prune-only",
        "--no-prune",
        "--base",
        "--remeasure",
        "--range",
        "--message",
        "--message-file",
        "--owner",
        "--owner-override",
        "--admission",
        "--check",
        "-",
        "check",
        "measure",
        "selections",
    ];
    let values = [
        "",
        "--",
        "-1",
        "1",
        "0",
        "+5",
        "3600000",
        "3600001",
        "18446744073709551615",
        "18446744073709551616",
        "all",
        "daily",
        "hourly",
        "weekly",
        "/x",
        "α\r\n\t",
        "a,b",
        "lane/",
        "+",
    ];
    let mut attempts = 0;
    let mut refusals = 0;
    for _ in 0..trials() {
        let mut args = heads[pick(heads.len())]
            .split(' ')
            .map(String::from)
            .collect::<Vec<_>>();
        for _ in 0..pick(5) {
            args.push(words[pick(words.len())].to_owned());
            match pick(5) {
                0 => {}
                1 => args.push(format!("{}", pick(4000000))),
                _ => args.push(values[pick(values.len())].to_owned()),
            }
        }
        let expected = stock(&args);
        assert_eq!(port(&args), expected, "{args:?}");
        refusals += usize::from(expected.is_err());
        let name: String = (0..pick(30)).map(|_| char::from(pick(256) as u8)).collect();
        let mut dst = [0u8; 256];
        let n = k::lo_cli_quote(name.as_bytes(), &mut dst).unwrap();
        assert_eq!(
            std::str::from_utf8(&dst[..n as usize]).unwrap(),
            shlex::try_quote(&name).unwrap_or_default(),
            "{name:?}"
        );
        attempts += 1;
    }
    println!(
        "{}",
        json!({"historical":history_trials(),"diagnostics":output_checks::compare(),"document":measurements,"drift":measurements,"argv":attempts,"refusals":refusals,"quote":attempts,"seed":48291273})
    );
}
