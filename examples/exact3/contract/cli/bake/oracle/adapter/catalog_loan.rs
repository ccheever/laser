use exact_plan::Plan;

fn name(b: &mut Vec<u8>, text: &str) {
    b.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
    b.extend(text.as_bytes());
}

pub fn publish(plan: &Plan, flags: [&[bool]; 4]) -> Vec<u8> {
    let mut b = vec![0];
    b.extend(u32::try_from(plan.resources.len()).unwrap().to_le_bytes());
    for (i, r) in plan.resources.iter().enumerate() {
        b.extend(flags.map(|col| col[i] as u8));
        name(&mut b, plan.str(r.name));
    }
    b
}

pub fn request(table: &[u8], op: u8, key: &str) -> Vec<u8> {
    let mut b = vec![op];
    b.extend(&table[..4]);
    if op == 2 {
        name(&mut b, key);
    }
    b.extend(&table[4..]);
    b
}
