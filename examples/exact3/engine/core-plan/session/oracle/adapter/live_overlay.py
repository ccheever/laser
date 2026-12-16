"""Keep committed clock storage in the K owner across calls to the clocks provider."""
from pathlib import Path
import shutil


def install_snapshot(root, replace):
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
    replace(source, "#[derive(Clone, Debug, PartialEq)]\npub struct TimeContext", " {",
            "#[derive(Clone, Debug)]\npub struct TimeContext")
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
