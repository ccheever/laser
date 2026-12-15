fn main() {
    let roles = vec![
        ("label".to_string(), false),
        ("Highlight".to_string(), true),
        ("Canvas".to_string(), true),
    ];
    let mut table = vec![];
    for (name, system) in &roles {
        table.push(*system as u8);
        table.extend((name.len() as u32).to_le_bytes());
        table.extend(name.as_bytes());
    }
    let queries = [
        "Highlight",
        "label",
        "-exact-label",
        "-exact-ink",
        "-exact-highlight",
        "LABEL",
        "-ExAcT-LabEl",
        "",
        "highligh",
        "highlightx",
        "-exact-",
        "cAnVaS",
    ];
    let lookup = |s: &str| {
        roles
            .get(k::forma_edit_role(&table, s.as_bytes()).unwrap() as usize)
            .map(|r| r.0.clone())
    };
    let use_k = std::env::args().nth(1).unwrap() == "k";
    for q in queries {
        assert_eq!(lookup(q), edit::role_key(&roles, q))
    }
    let start = std::time::Instant::now();
    let mut hash = 0u64;
    for _ in 0..50000 {
        for q in queries {
            let name = std::hint::black_box(q);
            let got = if use_k {
                lookup(name)
            } else {
                edit::role_key(&roles, name)
            };
            for b in got.as_deref().unwrap_or("-").bytes() {
                hash = hash.wrapping_mul(16777619) ^ u64::from(b);
            }
        }
    }
    println!(
        "{} {} {}",
        start.elapsed().as_nanos(),
        50000 * queries.len(),
        hash
    );
}
