use exact_session_host::{Answered, Verdict};
use exact_session_host_engine::Interim;
fn main() {
    let _launch = Interim::launch;
    for v in Verdict::ALL {
        let n = *v as u32;
        let spent = Answered::Replied(*v).admits_event();
        for m in [true, false] {
            println!("pub fn test_reply{n}_{m}() -> bool:\n\treturn se_journal(tag: 13, verdict: {n}, moved: {m}, admitted: true, keep: true)=={}\n",m && spent);
        }
    }
}
