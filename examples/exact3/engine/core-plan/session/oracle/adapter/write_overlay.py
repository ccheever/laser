"""Route explicit slots, router writes and data refreshes through the K batch."""
from pathlib import Path
import shutil


def install_writers(state, directory, replace):
    shutil.copyfile(Path(__file__).with_name("write_bridge.rs"), directory / "write_bridge.rs")
    with (directory / "port.rs").open("a") as source:
        source.write('\ninclude!("write_bridge.rs");\n')
    replace(directory / "hooks.rs", "            |_, _| {\n                Ok(ActionIntents {\n                    writes,",
            "            |_, _| Ok(()),", "            |_, _| port::write_slots(writes, journal),\n")
    replace(state, "                |_, _| {\n                    Ok(ActionIntents {\n                        writes: vec![(slot, value)],",
            "                |_, _| Ok(()),",
            "                |_, _| port::write_slots(vec![(slot, value)], Vec::new()),\n")
    turns = directory / "turns.rs"
    replace(turns, "fn refresh_rows(rows:", "impl<const DATA:", "")
    replace(turns, "use super::{Demand, Session};", "\n", "use super::Session;")
