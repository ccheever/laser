"""Wire the two named control queries into the disposable Units::select."""
from pathlib import Path

def connect(src, receipts):
    path=src/"units.rs"
    code=path.read_text().replace("mod legacy;", "mod legacy_reference;")
    start=code.index("        controls: Option<&BTreeMap<String, Vec<bool>>>,")
    end=code.index("        let owners:", start)
    code=code[:start]+"""        controls: Option<&crate::receipt::NamedControls>,
    ) -> Selection {
        let stride = self.units.len() + 1;
        let decisions = crate::receipt::select_controls(controls, changed, self.units.len());
        let queries = || changed.iter().zip(decisions.chunks_exact(stride));
"""+code[end:]
    start=code.index("changed.iter().find(|p| {",start)
    end=code.index("            Some(format!",start)
    code=code[:start]+"""queries().find_map(|(p, q)| (control(p) && q[0] == 1).then_some(p)) {
"""+code[end:]
    start=code.index("let hit = changed.iter().any",start)
    end=code.index("            if unit.gate()",start)
    code=code[:start]+"""let hit = queries().any(|(c, q)| match q[1 + index] {
                0 => self.reads(unit, c, None).is_some(),
                1 => true,
                2 => false,
                _ => unreachable!(),
            });
"""+code[end:]
    path.write_text(code+"\n"+Path("oracle/adapter/walk.rs").read_text())
    before="fn changed_readers(&self, units: &Units) -> BTreeMap<String, Vec<bool>>"
    assert receipts.count(before)==1
    return receipts.replace(before,"fn changed_readers(&self, units: &Units) -> NamedControls")

def fixture(src):
    helper=Path("../units/oracle/price_data.rs").read_text().split("fn lo_empty() -> Units",1)[1]
    with (src/"units.rs").open("a") as out:
        out.write("\n#[cfg(test)]\npub(crate) fn empty_for_controls() -> Units"+helper)
    return Path("oracle/named_cases.rs").read_text()
