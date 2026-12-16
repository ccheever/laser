from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
projections=("packs","rows")
faults={"solver_sweep_pairs":"()","solver_motion":"vec![0;bodies.len()]","wide_bytes":"0","compute_islands":"{s.roots=(0..s.bodies.len()).collect();}",
        "order_projection":"{self.sequence=(0..self.rows.len()).collect();0}",
        "arrangement":"false","form_groups":"()"}
def install(src,skip=False):
    for name in projections:
        spec=spec_from_file_location(name+"_provider",name+"/oracle/project.py")
        provider=module_from_spec(spec)
        spec.loader.exec_module(provider)
        provider.install(src)
    # The two standalone projections both introduce Row helpers.
    for path in ("solver/lanes.rs","solver/lanes/check.rs"):
        p=src/path
        s=p.read_text()
        for name in ("header","input"):
            s=s.replace("fn "+name+"(","fn pack_"+name+"(").replace("."+name+"(",".pack_"+name+"(")
        p.write_text(s)
    p=src/"solver.rs"
    s=p.read_text()
    bridge=Path(__file__).with_name("adapter").joinpath("bridge.rs").read_text()
    bridge+=Path(__file__).with_name("adapter").joinpath("loan.rs").read_text()
    bridge+=Path(__file__).with_name("adapter").joinpath("sweeps.rs").read_text()
    if skip:
        for name,ret in faults.items():
            at=bridge.index("{",bridge.index("fn "+name+"("))+1
            bridge=bridge[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+ret+';}'+bridge[at:]
    s=s[:s.index("fn root(")]+s[s.index("/// Portable bytes"):]
    a=s.index("pub(crate) fn wide_bytes(")
    s=s[:a]+bridge+s[s.index("#[allow(clippy::too_many_arguments)]",a):]
    s=s.replace("fn wide_bytes(rows:usize","pub(crate) fn wide_bytes(rows:usize")
    a=s.index("    /// Contact rows enter")
    s=s[:a]+s[s.index("    #[cfg(test)]\n    pub(crate) fn held_bytes",a):]
    a=s.index("        let b = &mut self.bodies;",s.index("    pub fn solve("))
    s=s[:a]+"        compute_islands(self);\n"+s[s.index("        let counted = self.order_rows",a):]
    a=s.index("/// Split each batch")
    s=s[:a]+s[s.index('#[cfg(test)]\n#[path = "../tests/unit/relax.rs"]',a):]
    p.write_text(s)
suites=[
    ("unit","3d",["--lib","--","--include-ignored","--test-threads=1","solver::lanes::tests::","relaxation_tests::","work_laws::","seeded_duplicate_gather_counts_both_gathers_after_one_body_is_dropped"]),
    ("cost","3d",["--test","cost_laws","--test","retained_allocation","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]
