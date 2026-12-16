// The same line sink on each side, excluding construction of the outer report.
#[path = "substitutes.rs"]
mod substitutes;
mod k { include!("checks.rs"); }
use std::hint::black_box;
use std::time::Instant;

#[derive(Default)]
struct CheckReport(Vec<u32>);
impl CheckReport {
    fn finding(&mut self, _: &str, line: usize, _: &str, _: &str) {
        self.0.push(line as u32);
    }
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let file = "web/main.rs";
    let text = "AgentStore AgentClip\n@exact/pkg\nAgentStore2\n// αAgentLibrary\n".repeat(32);
    let mut report = CheckReport(Vec::with_capacity(128));
    let mut lines = [0;128];
    let mut checksum=0;
    let start=Instant::now();
    for _ in 0..10000 {
        let result = if mode=="rust" {
            report.0.clear();
            substitutes::scan(black_box(file),black_box(&text), &mut report);
            &report.0[..]
        } else {
            let n=k::lo_checks_substitutes(black_box(file.as_bytes()),black_box(text.as_bytes()),&mut lines).unwrap();
            &lines[..n as usize]
        };
        assert_eq!(result.len(),64);
        for (i, &v) in result.iter().enumerate() {
            assert_eq!(v as usize, 4*(i/2)+1+i%2);
            checksum+=v;
        }
    }
    println!("{} {}", start.elapsed().as_nanos(),checksum);
}
