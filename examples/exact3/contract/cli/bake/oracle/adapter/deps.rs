use exact_plan::{Code, Plan};

fn word(b: &mut Vec<u8>, x: u32) {
    b.extend(x.to_le_bytes());
}
fn row(b: &mut Vec<u8>, c: Code) {
    word(b, c.offset);
    word(b, c.len);
}
fn table(b: &mut Vec<u8>, slot: usize, n: usize) {
    let pos = u32::try_from(b.len()).unwrap();
    b[slot * 4..slot * 4 + 4].copy_from_slice(&pos.to_le_bytes());
    word(b, n.try_into().unwrap());
}
pub fn pack(p: &Plan, flags: &[bool]) -> Vec<u8> {
    let mut b = vec![0; 32];
    table(&mut b, 0, p.slots.len());
    for x in &p.slots {
        row(&mut b, x.init)
    }
    table(&mut b, 1, p.derives.len());
    for x in &p.derives {
        row(&mut b, x.body)
    }
    table(&mut b, 2, p.resources.len());
    let mut names = Vec::new();
    for x in &p.resources {
        let name = p.str(x.source);
        for v in [
            x.args.start,
            x.args.len,
            x.gate.start,
            x.gate.len,
            names.len().try_into().unwrap(),
            name.len().try_into().unwrap(),
        ] {
            word(&mut b, v);
        }
        names.extend_from_slice(name.as_bytes());
    }
    table(&mut b, 3, p.actions.len());
    for x in &p.actions {
        row(&mut b, x.body)
    }
    table(&mut b, 4, p.resource_pages.len());
    for x in &p.resource_pages {
        word(&mut b, x.resource.0);
        row(&mut b, x.query_key_expr)
    }
    table(&mut b, 5, p.args.len());
    for x in &p.args {
        row(&mut b, x.expr)
    }
    table(&mut b, 6, names.len());
    b.extend(names);
    table(&mut b, 7, flags.len());
    b.extend(flags.iter().map(|&x| u8::from(x)));
    b.extend_from_slice(&p.code);
    b
}
