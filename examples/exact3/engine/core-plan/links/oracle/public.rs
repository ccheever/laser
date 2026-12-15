use exact_core_plan::*;

fn main() {
    // The full engine and paged source chains from src/tests.rs, followed
    // by single operations, order reversals and seeded compositions.
    for (i, start) in [READS, CALL_SENDS, HTTP_SENDS, SOURCES, SCHEDULED_HTTP_SENDS].iter().enumerate() {
        let mut seed = 0xc03015u32;
        for input in ["5023","6","","0","1","2","3","4","5","32","33","65","56","0123456","-","-","-"] {
            let random: String = (0..12).map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (b'0' + ((seed >> 12) % 7) as u8) as char
            }).collect();
            let ops = if input == "-" { &random } else { input };
            let mut s = **start;
            for op in ops.bytes() {
                s = match op {
                    b'0' => s.with_viewport(),
                    b'1' => s.with_terminal_surface(),
                    b'2' => s.with_host_facts(),
                    b'3' => s.with_page(),
                    b'4' => s.with_accounts(),
                    b'5' => s.with_members(),
                    b'6' => s.with_pages(),
                    _ => unreachable!(),
                }
            }
            println!("source\t{i}\t{ops}\t{}\t{}", s.reads_page() as u32, s.has_schedule() as u32);
        }
    }
}
