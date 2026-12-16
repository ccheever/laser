"""Route region loans through the session without changing Rust tests."""
from pathlib import Path
import shutil


def install_region_loans(state, directory, replace):
    shutil.copyfile(Path(__file__).with_name("region_bridge.rs"), directory / "region_bridge.rs")

    def rewrite(path, old, new, n=1):
        text = path.read_text()
        assert text.count(old) == n, (path, old, text.count(old))
        path.write_text(text.replace(old, new))

    replace(state, "    /// The kept occurrences", "\n}", """    rows: Option<(crate::KeptLinks, Box<dyn core::any::Any>)>,
    port: port::Port,""")
    replace(state, "impl MountedRegion {", "    /// Render every occurrence", """include!("state/region_bridge.rs");

impl MountedRegion {
""")
    replace(state, "    fn install_region(&mut self,", "\n}", "")
    rewrite(state, "match &region.rows {", "match region.kept() {")
    rewrite(state, ".region.as_ref()?.rows.is_some()", ".region.as_ref()?.kept().is_some()")
    rewrite(state, "self.rows.is_some()", "self.kept().is_some()")
    rewrite(state, "self.rows.is_none()", "self.kept().is_none()")
    replace(state, "        self.windows()\n            .and_then(|windows| windows.instances",
            "\n    }", """        region.instances(self.windows().and_then(|windows| windows.instances(&self.core, id)))""")

    mount = directory / "mount.rs"
    rewrite(mount, "            state.region = Some(MountedRegion {", """            let port = MountedRegion::register(
                state.session_port.as_ref().unwrap(), kept.is_some(),
                program.is::<list::forest::Payload>(), positions,
            )?;
            state.region = Some(MountedRegion {""")
    rewrite(mount, "                rows: kept,\n                positions,",
            "                rows: kept,\n                port,")

    path = directory / "settlement.rs"
    rewrite(path, "region.rows.is_none()", "region.kept().is_none()")
    rewrite(path, "match &region.rows {", "match region.kept() {")
    rewrite(path, "region.rows.is_some()", "region.kept().is_some()", 2)
    rewrite(path, "region.rows.as_ref()", "region.kept()", 2)
    rewrite(path, "positions: region.positions,", "positions: region.member(7, 0) != 0,")

    feedback = directory / "list" / "feedback.rs"
    rewrite(feedback, "positions: region.positions,", "positions: region.member(7, 0) != 0,")
    rewrite(feedback, "region.rows.as_ref()?.1", "region.kept()?.1")
    rewrite(feedback, "region.rows.as_ref().map(", "region.kept().map(")
    rewrite(feedback, "links: region\n                .rows\n                .as_ref()",
            "links: region.kept()")
