"""Install K providers only in the scratch build."""
import shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for p in (oracle/"adapter").glob("*.rs"):shutil.copy(p,src)
    shutil.copy(oracle/"ck_input.rs",src)
    shutil.copy(oracle/"arg_input.rs",src)
    shutil.copy(oracle/"graph_input.rs",src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod ck; mod ck_input; mod arg_input; mod graph_input;\n")
    p=src/"checks.rs"
    s=p.read_text()
    s=s[:s.index("/// Whether a roster")]+'include!("ck_accept.rs");\ninclude!("ck_cycles.rs");\npub(super) use super::enums::accepts_expr;\n'+s[s.index("/// The lexical scope"):]
    s=s[:s.index("pub(crate) fn option_field_error")]
    for module in ("midi","open_url","permission","observe","sounds"):
        s=s.replace(f"mod {module};\n","")
        (src/"checks"/(module+".rs")).unlink()
    s=s[:s.index("/// The three pickers")]+'include!("ck_command.rs");\n'+s[s.index("#[inline(never)]\nfn check_view_element"):]
    p.write_text(s)
