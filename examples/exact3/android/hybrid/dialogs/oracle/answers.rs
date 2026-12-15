pub fn words(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|w| w.to_le_bytes()).collect()
}
pub fn answered(t: &DialogTail, n: usize) -> Vec<u32> {
    let mut d = vec![n as u32, t.dialogs.len() as u32];
    let mut p = 8;
    fn strings(p: &mut u32, d: &mut Vec<u32>, a: &str, b: &str) {
        for s in [a, b] {
            *p += 4;
            d.extend([*p, s.len() as u32]);
            *p += s.len() as u32;
        }
    }
    for r in &t.dialogs {
        d.extend([
            r.node,
            r.generation,
            r.kind as u32,
            r.commanded as u32,
            r.closedby as u32,
            r.open as u32,
        ]);
        p += 12;
        strings(&mut p, &mut d, &r.title, &r.message);
        d.push(r.actions.len() as u32);
        p += 4;
        for a in &r.actions {
            d.extend([a.node, a.generation, a.style as u32, a.enabled as u32]);
            p += 10;
            strings(&mut p, &mut d, &a.title, &a.test_id);
        }
    }
    d.push(t.open_stack.len() as u32);
    d.extend(&t.open_stack);
    assert_eq!(n, p as usize + 4 + 4 * t.open_stack.len());
    d
}
pub fn wire(t: &DialogTail) -> Vec<u8> {
    let mut buf = words(&[DIALOG_TAIL_MAGIC, t.dialogs.len() as u32]);
    for r in &t.dialogs {
        buf.extend(words(&[r.node, r.generation]));
        buf.extend([r.kind, r.commanded as u8, r.closedby, r.open as u8]);
        push_str(&mut buf, &r.title);
        push_str(&mut buf, &r.message);
        buf.extend(words(&[r.actions.len() as u32]));
        for a in &r.actions {
            buf.extend(words(&[a.node, a.generation]));
            buf.extend([a.style, a.enabled as u8]);
            push_str(&mut buf, &a.title);
            push_str(&mut buf, &a.test_id);
        }
    }
    buf.extend(words(&[t.open_stack.len() as u32]));
    buf.extend(words(&t.open_stack));
    buf
}
