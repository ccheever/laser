// Synthetic preorder snapshots and bit-exact revision geometry.
fn main() {
    let mut state = 0x8452_c501u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let keys = ["", "name", "naMe", "é", "é", "🌿"];
    for case in 0..32 {
        let key = keys[next() as usize % keys.len()];
        let mut rows = Vec::new();
        let mut ids = Vec::new();
        let mut first = None;
        for _ in 0..case % 17 {
            let id = next();
            let name = keys[next() as usize % keys.len()];
            let text = format!("{}-{}", key, next());
            rows.push(format!("[{id},\"{name}\",\"{text}\"]"));
            if name == key {
                ids.push(id);
                first.get_or_insert(text);
            }
        }
        let want = first.map_or("null".to_string(), |s| format!("\"{s}\""));
        println!(r#"["seed",["lookup","{key}",[{}],{ids:?},{want}]]"#, rows.join(","));

        let mut nodes = Vec::new();
        let mut children = Vec::new();
        let n = next() % 8 + 1;
        for i in 0..n {
            let count = next() % 4;
            nodes.extend([10 + i, u32::try_from(children.len()).unwrap(), count, next(), next(), next()]);
            children.extend((0..count).map(|_| 10 + next() % (n + 1)));
        }
        let result = nodes.chunks_exact(6).find(|r| r[2] == 2).and_then(|list| {
            let id = children[list[1] as usize + 1];
            let row = nodes.chunks_exact(6).find(|r| r[0] == id)?;
            Some(format!("{:?}", [list[4], row[3], row[5]]))
        }).unwrap_or_else(|| "null".into());
        println!(r#"["seed",["scene",{nodes:?},{children:?},{result}]]"#);
    }
}
