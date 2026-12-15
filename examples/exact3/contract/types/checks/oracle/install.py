"""Install K providers only in the scratch build."""
import shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for p in (oracle/"adapter").glob("*.rs"):shutil.copy(p,src)
    shutil.copy(oracle/"ck_input.rs",src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod ck; mod ck_input;\n")
    p=src/"checks.rs"
    s=p.read_text()
    s=s[:s.index("/// Whether a roster")]+'include!("ck_accept.rs");\n'+s[s.index("/// Reject recursive functions"):]
    s=s[:s.index("/// Check compatibility")]+s[s.index("/// Reject shape cycles"):]
    s=s[:s.index("pub(crate) fn option_field_error")]
    p.write_text(s)
