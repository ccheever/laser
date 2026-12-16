fn check_pieces(i: usize, raw: &[u8], arity: u32, stock: &ArgAnswer) {
    let [pos, x, y, n] = stock.progress;
    let parts = match Pieces::read(raw) {
        Err(err) => {
            assert_eq!(
                err,
                (stock.code, pos as usize, x as u32, y as u32),
                "{i} {raw:?}"
            );
            return;
        }
        Ok(p) => p,
    };
    assert_eq!(
        (parts.used, parts.arity),
        (pos as usize, n as usize),
        "{i} {raw:?}"
    );
    if parts.arity != arity as usize {
        assert_eq!(stock.code, u32::MAX - 1);
        return;
    }
    assert_eq!(stock.code, 0);
    let mut queue = Vec::new();
    let mut at = parts.cursor[0];
    for _ in 0..parts.arity {
        queue.push(at);
        at = parts.nodes[at].next;
    }
    let mut text = 0;
    for j in 0..stock.heads.len() {
        let index = queue[j];
        let node = &parts.nodes[index];
        let [tag, count, bits] = node.meta;
        assert_eq!((tag << 32) | count, stock.heads[j], "{i} {raw:?}");
        let payload = if tag >= 5 {
            let first = queue.len();
            let mut k = index + 1;
            for _ in 0..count {
                queue.push(k);
                k = parts.nodes[k].next;
            }
            assert_eq!(k, node.next);
            first as u64
        } else if tag == 2 {
            let offset = text;
            text += count as usize;
            assert_eq!(
                &raw[node.end - count as usize..node.end],
                &stock.text[offset..text],
                "{i} {raw:?}"
            );
            offset as u64
        } else {
            bits
        };
        assert_eq!(payload, stock.data[j], "{i} {raw:?}");
    }
    assert_eq!((queue.len(), text), (stock.heads.len(), stock.text.len()));
}
