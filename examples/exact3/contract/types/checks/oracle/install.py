"""Install K providers only in the scratch build. Keep the original tests."""
import shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for p in (oracle/"adapter").glob("*.rs"):shutil.copy(p,src)
    for name in ("ck_input","arg_input","graph_input","view_input"):
        shutil.copy(oracle/(name+".rs"),src)
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod ck; mod ck_input; mod arg_input; mod graph_input; mod view_input;\n")
    for module in ("midi","open_url","permission","observe","sounds"):
        (src/"checks"/(module+".rs")).unlink()
    (src/"ck_values.rs").replace(src/"checks/values.rs")
    p=src/"checks.rs"
    s=p.read_text()
    tests=s[s.index('#[path = "checks/values.rs"]'):s.index("pub(crate) fn option_field_error")]
    p.write_text(s[:s.index("mod midi;")].replace("UnOp, HOST_COMMANDS,","").replace("TypeExpr,","").replace("{BTreeMap, BTreeSet}","BTreeMap")+
                 "pub(super) use super::enums::accepts_expr;\n"+
                 "".join(f'include!("ck_{name}.rs");\n' for name in ("accept","cycles","command","attr","view","owners"))+tests)
