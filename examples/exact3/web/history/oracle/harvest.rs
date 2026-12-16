include!(env!("REFERENCE"));

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|v| format!("{v:02x}")).collect()
}

fn emit(name: &str, m: &[u32], data: &[u8], answer: &[u8]) {
    println!("{name}\t{}\t{}\t{}", m.iter().map(u32::to_string).collect::<Vec<_>>().join(","), hex(data), hex(answer));
}

include!("boundaries.rs");
fn main() {
    if std::env::var_os("HISTORY_CHECKED").is_some() {return checked_pairs()}
    boundaries();
    part_vectors();
    scan_vectors();
    let mut inputs: Vec<_> = ["", "verdict='Accepted';", "verdict='Accepted';verdict='Accepted';",
        "λ\0verdict='Accepted';🔥", "verdict='Accepted'", "verdict='Refused';"].map(String::from).into();
    // Streamed parts back off to a scalar boundary before a possible marker.
    inputs.extend([format!("{}verdict='Accepted';{}","🔥".repeat(30),"é".repeat(20)),"λ".repeat(70),
        format!("{}verdict='Acc{}verdict='Accepted';","é".repeat(13),"🔥".repeat(7))]);
    let root = std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap()).join("web/src");
    for name in ["region-turn.js", "resource-turn.js", "mutation.js"] {
        let text = std::fs::read_to_string(root.join(name)).unwrap();
        inputs.extend(text.lines().filter(|line| line.contains("verdict='Accepted';")).map(String::from));
    }
    let mut seed = 817u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push(format!("{seed}verdict='Accepted';{}", seed.reverse_bits()));
    }
    for s in inputs {
        for on in [false,true] {
            emit("persist_commit",&[on as u32],s.as_bytes(),wire_commit(on,s.clone()).as_bytes());
        }
    }
    for (i,value) in [0, 9, 10, 11, u32::MAX].into_iter().flat_map(|i|[(i,"a(1,'α')"),(i,"a(1,'α','λ🔥λ🔥λ🔥λ🔥λ🔥λ🔥λ🔥λ🔥λ🔥λ🔥')")]) {
        emit("persist_init",&[i,0,11,u32::MAX],value.as_bytes(),
            wrap_init(&[(0,1),(11,0),(u32::MAX as usize,2)],i as usize,value.into()).as_bytes());
    }
}
