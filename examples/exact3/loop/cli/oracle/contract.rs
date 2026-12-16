// Run separately for each generated entry. An answer from the reference
// alone cannot certify a call. The witness is inserted after the FFI call.
#[path = "observed.rs"]
mod k;
use std::sync::atomic::{AtomicU32, Ordering};
static ENTERED: AtomicU32 = AtomicU32::new(0);
fn observe(name: &str) {
    if std::env::args().nth(1).as_deref() == Some(name) {
        ENTERED.fetch_add(1, Ordering::Relaxed);
    }
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let target = &args[1];
    let mut dst = [0; 2048];
    let mut state = [0; 48];
    let mut tmp = [0; 128];
    // Each branch has the same result conversion as the adapter.
    let result = match target.as_str() {
        "lo_cli_project" => {
            let n = k::lo_cli_project(&[0; 5], b"x", &[1], 3, &mut tmp).unwrap();
            format!("{n},{},{},{},{}", tmp[0], tmp[1], tmp[2], tmp[3])
        }
        "lo_cli_step" => {
            let op = k::lo_cli_step(0, 5, b"check\0", &mut state, &mut [], &[]).unwrap();
            format!("{op},{}", state[17])
        }
        "lo_cli_rank" => {
            let count = k::lo_cli_rank(
                b"x",
                &[1, 10, 2, 1],
                true,
                &mut [0; 2],
                &mut [0; 3],
                &mut tmp,
            )
            .unwrap();
            format!("{count},{},{},{}", tmp[1], tmp[2], tmp[3])
        }
        "lo_cli_part" => k::lo_cli_part(b"cargo build && true", 0)
            .unwrap()
            .to_string(),
        "lo_cli_reading" => k::lo_cli_reading(
            true, true, false, false, false, false, true, 1, true, 0, 0, &mut state,
        )
        .unwrap()
        .to_string(),
        "lo_cli_millis" => k::lo_cli_millis(0.125f64.to_bits(), 0, true)
            .unwrap()
            .to_string(),
        "lo_cli_finish" => k::lo_cli_finish(false, false, false, true, false, false, 0)
            .unwrap()
            .to_string(),
        "lo_cli_sort" => {
            let mut ids = [0; 2];
            let ok = k::lo_cli_sort(b"ab", &[1, 1, 0x100000001, 2], &mut ids).unwrap();
            format!("{ok},{},{}", ids[0], ids[1])
        }
        _ => {
            let n = match target.as_str() {
                "lo_cli_batch" => {
                    let mut w = [0; 11];
                    let code =
                        k::lo_cli_batch(&[0; 24], &state, &[], true, &mut w, &mut [], &mut dst)
                            .unwrap();
                    assert_eq!(code, 0);
                    w[9] as u32
                }
                "lo_cli_pending" => {
                    let mut input = [0u8; 73];
                    input[8] = 1;
                    input[16] = 1;
                    input[32] = 1;
                    input[36] = 72;
                    input[56] = 1;
                    input[60] = 72;
                    input[72] = 109;
                    state[4] = 24;
                    state[31] = 1;
                    state[26] = 9;
                    state[27] = 100;
                    let code = k::lo_cli_pending(
                        &input,
                        &state,
                        b"x=1\n",
                        &mut tmp,
                        &mut dst,
                        &mut [0; 256],
                        &mut [0; 64],
                        &mut [0; 128],
                    )
                    .unwrap();
                    assert_eq!(code, 0);
                    tmp[0] as u32
                }
                "lo_cli_selections" => k::lo_cli_selections(
                    30000,
                    b"cargo testztrue",
                    &[0, 9, 0, 10, 0, 0, 0xa00000001, 0xb00000004, 1, 0],
                    &[0, 10],
                    &[],
                    &mut [0; 2],
                    &mut [0; 1],
                    &mut [0; 1],
                    &mut [0; 512],
                    &mut dst,
                )
                .unwrap() as u32,
                "lo_cli_paths" => k::lo_cli_paths(
                    b"",
                    &[u64::MAX; 27],
                    b"/cwd",
                    b"",
                    b"cache",
                    b"",
                    2,
                    &mut dst,
                    &mut tmp,
                )
                .unwrap(),
                "lo_cli_queue" => k::lo_cli_queue(
                    b"a b",
                    &[250, 2, 3, 0.125f64.to_bits()],
                    &[3, 7, 2],
                    &[],
                    false,
                    true,
                    &mut [],
                    &mut [],
                    &mut [],
                    &mut dst,
                )
                .unwrap(),
                "lo_cli_problem" => k::lo_cli_problem(16, b"", b"", &mut dst).unwrap(),
                "lo_cli_reason" => k::lo_cli_reason(2, b"", 0, 0, &mut dst).unwrap(),
                "lo_cli_empty" => k::lo_cli_empty(0, 1, &mut dst).unwrap(),
                "lo_cli_failure" => k::lo_cli_failure(b"gate", b"", &mut dst).unwrap(),
                "lo_cli_record" => k::lo_cli_record(b"log", &mut dst).unwrap(),
                "lo_cli_drift" => {
                    k::lo_cli_drift(b"", true, false, false, 1, &mut tmp, &mut dst).unwrap() as u32
                }
                "lo_cli_document" => k::lo_cli_document(
                    b"check = 'true'\n",
                    b"loop/tables/units/measure-pass.toml",
                    b"measure-pass",
                    &[9, 30, 5, 1, 10, 30, 100],
                    &mut [0; 512],
                    &mut [0; 64],
                    &mut dst,
                )
                .unwrap() as u32,
                "lo_cli_cost" => k::lo_cli_cost(b"a", 13, 3, 10, &mut dst).unwrap(),
                "lo_cli_landing" => {
                    k::lo_cli_landing(250, 2, 3, 1, 0.125f64.to_bits(), true, &mut dst).unwrap()
                }
                "lo_cli_miss" => k::lo_cli_miss(b"a b", 7, 2, false, true, &mut dst).unwrap(),
                "lo_cli_measurement" => k::lo_cli_measurement(
                    b"1234",
                    &[
                        0,
                        0,
                        1,
                        0x100000001,
                        0x200000001,
                        0x300000001,
                        0,
                        1,
                        2,
                        3,
                        u64::MAX,
                        u64::MAX,
                        84,
                    ],
                    &mut dst,
                )
                .unwrap(),
                "lo_cli_selection" => k::lo_cli_selection(
                    b"cargo testztrue",
                    &[0, 9, 0, 10, 0, 0, 0xa00000001, 0xb00000004, 1, 0],
                    &mut dst,
                )
                .unwrap(),
                "lo_cli_report" => k::lo_cli_report(
                    true,
                    30000,
                    args[4].as_bytes(),
                    &[args[4].len() as u64],
                    &[],
                    &mut dst,
                )
                .unwrap(),
                _ => panic!("entry without a contract"),
            };
            String::from_utf8(dst[..n as usize].to_owned()).unwrap()
        }
    };
    let answer = if matches!(args[2].as_str(), "reference" | "discard") {
        &args[3]
    } else {
        &result
    };
    assert_eq!(answer, &args[3], "response differs");
    assert_eq!(ENTERED.load(Ordering::Relaxed), 1, "no K call");
    assert_eq!(result, *answer, "discarded K response");
}
