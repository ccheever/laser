// The command callback and clock checker are extracted unchanged by
// generate.py. The provider below only visits supplied rows.
mod exact_plan {
    pub struct Plan<'a>(pub &'a [(&'a str, u64)]);
}
mod exact_core_plan {
    pub fn any_command(
        plan: &super::exact_plan::Plan,
        mut pred: impl FnMut(&str, u64) -> bool,
    ) -> bool {
        plan.0.iter().any(|&(s, n)| pred(s, n))
    }
}
type Result<T> = std::result::Result<T, String>;
mod k {
    include!(concat!(env!("CAP"), "/abi/capture.rs"));
}
fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*seed >> 32) as usize
}
fn rendered(op: u32, f: u32, part: u32, t: &str) -> String {
    let mut bytes = [0; 256];
    let n = k::at_capture_render(op, f, part, t.as_bytes(), &mut bytes).unwrap();
    String::from_utf8(bytes[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}
fn main() {
    let mut seed = 1177;
    let words = [
        "share",
        "openURL",
        "openurl",
        "shareX",
        "openURL\0",
        "\n",
        "",
        "é",
        "share",
        "openURL",
        "openURL",
    ];
    let counts = [0, 1, 2, 3, 4294967297, u64::MAX, 1, 2];
    let archives = [
        "image_reports",
        "images",
        "inputs",
        "vectors",
        "images_shown",
        "shown",
        "image_report",
        "inputsX",
        "",
        "\n💡",
    ];
    let flags = [
        "-D",
        "CLOCK",
        "CAPTURED_CLOCK",
        "-D",
        "CLOCKX",
        "CAPTURED_CLOCK\0",
        "-D",
        "CLOCK",
        "-D",
        "CAPTURED_CLOCK",
        "",
    ];
    let mut calls = 0u64;
    let mut lists = 0u64;
    let mut args = Vec::new();
    for i in 0..1_000_000 {
        let mut rows = [("", 0); 9];
        let mut mask = 0;
        let n = next(&mut seed) % 10;
        for row in &mut rows[..n] {
            *row = (
                words[next(&mut seed) % words.len()],
                counts[next(&mut seed) % counts.len()],
            );
            mask = k::at_capture_command(mask, row.0.as_bytes(), row.1).unwrap();
            calls += 1;
        }
        let plan = exact_plan::Plan(&rows[..n]);
        let (a, b) = (i & 1 != 0, i & 2 != 0);
        assert_eq!(mask & 1 != 0, sharing::uses_share(&plan), "{:?}", plan.0);
        assert_eq!(mask & 2 != 0, sharing::uses_open_url(&plan), "{:?}", plan.0);
        let v = k::at_capture_refusal(mask, a, b).unwrap();
        let refusal = (v != 0).then(|| (rendered(2, v, 0, ""), rendered(2, v, 1, "")));
        assert_eq!(
            refusal.as_ref().map(|(a, b)| (a.as_str(), b.as_str())),
            sharing::command_refusal(&plan, a, b),
            "{:?}",
            plan.0
        );
        let capture = (i % 3 != 0).then_some(CapturedInputs {
            clock: b,
            shown: false,
        });
        let archive = archives[next(&mut seed) % archives.len()];
        args.clear();
        let mut state = 0;
        for _ in 0..next(&mut seed) % 15 {
            let arg = flags[next(&mut seed) % flags.len()];
            args.push(arg.to_owned());
            state = k::at_capture_define(state, arg.as_bytes()).unwrap();
        }
        let good = k::at_capture_clock(
            a,
            capture.map_or(0, |r| 1 + 2 * r.clock as u32),
            state,
            archive.as_bytes(),
        )
        .unwrap();
        let err = (!good).then(|| rendered(13, 0, 0, archive));
        assert_eq!(
            err,
            check_clock(a, capture, archive, &args).err(),
            "clock {a} {capture:?} {archive} {args:?}"
        );
        lists += 1;
    }
    println!("{calls} {lists}");
}
