"""Use the unmodified literal scan, eligibility condition and binder."""
from pathlib import Path
import shutil


def scan(pin, work):
    code = (pin / "engine/core-plan/src/code.rs").read_text()
    source = code[code.index("use exact_plan::{bytes::Reader"):code.index("/// Distinct action bodies")]
    source += code[code.index("#[derive(Clone, Copy, Debug)]\npub(crate) enum Value"):code.index("/// Rank settled roots")]
    (work / "scan.rs").write_text(source)


def fixtures(pin, work):
    scan(pin, work)
    root = pin / "engine/core-plan/src"
    style = (root / "computed.rs").read_text()
    prepare = style[style.index("    pub(crate) fn prepare("):style.index("pub trait BoundStyle")]
    mount = (root / "state/mount.rs").read_text()
    test = mount[mount.index("            let forms = if SELECT"):mount.index("            bindings.push((field, value")]
    source = "impl StyleUnit {\n" + prepare + """
fn choose<const SELECT: u32>(p: &Plan, b: BindingsRow, field: Field, paint: bool, links: Links)
    -> Result<Option<Box<dyn BoundStyle>>, String> {
""" + test.replace("crate::", "self::") + "    Ok(forms)\n}\n"
    (work / "stock_bound.rs").write_text(source)
    shutil.copy(Path(__file__).with_name("style_reference.rs"), work)
