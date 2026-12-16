"""Keep committed clock storage in the K owner across calls to the clocks provider."""
from pathlib import Path
import shutil


def install_snapshot(root, replace, *, session_abi=False):
    source = root / "src/live_time.rs"
    shutil.copyfile(Path(__file__).with_name("live_bridge.rs"), root / "src/live_bridge.rs")
    replace(source, "#[derive(Clone)]\npub(crate) struct LiveTimes", "fn dispatch(",
            'include!("live_bridge.rs");\n\n')
    replace(source, "        let mut value = [0];", "    pub(crate) fn stage(", """        let mut meta = [0; 4];
        self.snapshot.query(3, &mut meta).then(|| f64::from_bits(meta[0]))
    }
    pub(crate) fn has_text(&self, id: SlotId) -> bool {
        self.snapshot.query(4, &mut [bits(id), 0, 0, 0])
    }
""")
    if session_abi:
        replace(source, "#[derive(Clone, Debug, PartialEq)]\npub struct TimeContext", " {",
                "#[derive(Clone, Debug)]\npub struct TimeContext")
    else:
        # Standalone clocks has its own public TimeContext equality
        # and effect driver. It borrows only the immutable snapshot.
        bridge = root / "src/live_bridge.rs"
        body = bridge.read_text()
        bridge.write_text(body[body.index("#[allow(unused_imports, dead_code)]"):])
    text = source.read_text()
    for old, new in [
        ("let mut sizes = [0; 3];", "let old = self.snapshot.lend()?;\n        let mut sizes = [0; 3];"),
        ("&self.rows", "&old.rows"),
        ("&self.bytes", "&old.bytes"),
        ("&self.meta", "&old.meta"),
        ("&self.key", "&old.key"),
        ("let (meta, key) = context(", "let (meta, mut key) = context("),
        ("                meta,\n                key,\n                rows,\n                bytes,",
         "                snapshot: Snapshot::new(meta, &mut key, &mut rows, &mut bytes)?,"),
    ]:
        assert old in text, old
        text = text.replace(old, new)
    source.write_text(text)
    if not session_abi:
        return
    replace(source, "        let mut cursor = [0; 5];", "        dispatch(k::cp_clocks_layout(&rows, 0, &mut sizes))?", """        let mut cursor = [0; 5];
        let mut call = [0; 8];
        assert!(k::cp_present_open(1, 2, &mut call).unwrap());
        let mut fault = None;
        let mutated = loop {
            let op = k::cp_session_present(
                &rows, &effects, bytes.len() as u64, &mut cursor, &mut call,
            ).unwrap();
            let id = slot(call[2]);
            let text = || core::str::from_utf8(&bytes[call[3] as usize..call[4] as usize]).unwrap();
            let enabled = call[5] != 0;
            let mut answer = 0;
            let response = match (op, call[1]) {
                (0, _) => break false,
                (1, 1) => turn.set_text_reservation(id, enabled.then(text)),
                (2, 1) => turn.text_present(id, enabled),
                (3, 1) => turn.set_text(id, text()),
                (4, 2) => {
                    answer = u32::from(names.role(id).is_some());
                    Ok(())
                }
                (5, 2) => names.show(id, enabled),
                (10, _) => return Err(fault.unwrap_or(CoreFault::InvalidPlan)),
                (11, _) => break true,
                _ => return Err(CoreFault::InvalidPlan),
            };
            if let Err(error) = response {
                fault = Some(error);
                answer = 2;
            }
            assert_eq!(k::cp_present_reply(op, call[1] as u32, bits(id), answer, &mut call).unwrap(), answer);
        };
""")


def install_session_pages(root, replace):
    bridge = root / "src/live_bridge.rs"
    body = bridge.read_text()
    for old, new in [
        ("struct SnapshotLoan {", "struct SnapshotLoan {\n    span: u64,"),
        ("let mut rows = vec![0; meta[0]", "let span = meta[3];\n        let mut rows = vec![0; meta[0]"),
        ("SnapshotLoan { meta,", "SnapshotLoan { span, meta,"),
    ]:
        assert body.count(old) == 1
        body = body.replace(old, new)
    bridge.write_text(body + "\n" + Path(__file__).with_name("live_pages.rs").read_text())
    source = root / "src/live_time.rs"
    replace(source, "        if streamed(&ctx.locale, &ctx.time_zone)",
            "            dispatch(k::cp_clocks_stage_stream(", """        if streamed(&ctx.locale, &ctx.time_zone) || old.span != 0 {
            let mut state = [0; 2];
            let mut tail = [0; 704];
            self.snapshot.compare(&old, ctx, &mut state, &mut tail)?;
""")
    replace(source, "snapshot: Snapshot::new(meta,", "&mut key,",
            "snapshot: Snapshot::stage(ctx, meta, ")
