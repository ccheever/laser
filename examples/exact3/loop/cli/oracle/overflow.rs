#[path = "abi/cli.rs"]
mod k;

fn main() {
    let checked = cfg!(cli_checked);
    std::panic::set_hook(Box::new(|_| {}));
    let mut cases = 0;
    for ms in [
        0u64,
        50,
        51,
        9223372036854775800,
        9223372036854775801,
        u64::MAX,
    ] {
        let answer = std::panic::catch_unwind(|| ms.saturating_mul(2).max(1).div_ceil(100) * 100);
        assert_eq!(k::lo_cli_budget(ms, checked).unwrap(), answer.unwrap_or(0));
        cases += 1;
    }
    for add in [0u64, 1, 2] {
        let sum = std::panic::catch_unwind(|| std::hint::black_box(u64::MAX) + add);
        let mut out = [0; 12];
        let n = k::lo_cli_rank(
            b"x",
            &[1, u64::MAX, 0, 0, 1, add, 0, 0],
            checked,
            &mut [0; 2],
            &mut [0; 6],
            &mut out,
        )
        .unwrap();
        match sum {
            Ok(v) => assert_eq!((n, out[1]), (1, v)),
            Err(_) => {
                assert_eq!(n, 5);
                assert_eq!(out, [0; 12]);
            }
        }
        cases += 1;
    }
    println!("{cases}");
}
