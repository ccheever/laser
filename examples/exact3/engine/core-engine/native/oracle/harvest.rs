pub(super) mod packet;
#[cfg(test)]
impl Dialogs {
    pub fn publish(
        &self,
        tables: &mut exact_scene::Tables,
        links: Option<NativeTables>,
        numbers: &NodeNumbers,
        rows: &PublishedRows,
        reader: &ReaderProjection,
    ) -> Result<(), String> {
        use std::io::Write;
        let mut p = packet::Packet::dialogs(self, tables, links, numbers, rows, reader);
        let result = self.reference_publish(tables, links, numbers, rows, reader);
        let mut answer = vec![0u32; p.words.len()];
        let err = match &result {
            Ok(_) => 0u64,
            Err(e) if e == POPOVER_ERR => 5,
            Err(e) if e.starts_with("dialog node ") => {
                (e.split_whitespace().nth(2).unwrap().parse::<u64>().unwrap() << 32) | 6
            }
            Err(e) => panic!("unrecorded error {e}"),
        };
        if err == 0 {
            for (m, _) in tables.sides.context_menus.values() {
                answer[p.at(m.node) as usize] = m.target;
            }
            for (v, _) in tables.sides.invocations.values() {
                let i = p.at(v.node) as usize;
                answer[i + 1] = v.target;
                answer[i + 2] = v.command;
            }
            for (v, _) in tables.sides.dialogparts.values() {
                let i = p.at(v.node) as usize;
                answer[i + 3..i + 6].copy_from_slice(&[v.owner, v.part, v.style]);
            }
            for (v, s) in tables.sides.dialogs.values() {
                let i = p.at(v.node) as usize;
                answer[i + 6..i + 12].copy_from_slice(&[
                    v.kind + 1,
                    v.commanded,
                    v.closedby,
                    v.has_detents,
                    v.grabber,
                    if s.is_empty() { 0 } else { p.text(s) },
                ]);
            }
        }
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::var("CE_TRACE").unwrap())
            .unwrap();
        writeln!(
            f,
            "{}",
            serde_json::json!([
                std::thread::current().name(),
                p.words,
                p.edges,
                p.pool,
                err,
                answer
            ])
        )
        .unwrap();
        result
    }
}
