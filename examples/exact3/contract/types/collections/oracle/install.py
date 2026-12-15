"""Replace covered collection entry points only in the disposable tree."""
import shutil

def install(src,group,original_src):
    for p in (group/"oracle/adapter").glob("*.rs"):shutil.copy(p,src)
    for p in (group/"oracle").glob("*_input.rs"):shutil.copy(p,src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod co;\n")
    path=src/"collections.rs"
    s=path.read_text()
    s=s[:s.index("/// Refuse the second collection")]+'include!("count.rs");\n\n'+s[s.index("/// Each field"):]
    s=s[:s.index("pub(super) fn window_error")]+s[s.index("impl Collections {\n    fn check_windows"):]
    s=s[:s.index("/// Each field")]+'include!("row.rs");\n'+s[s.index("pub(super) fn declare"):]
    s=s[:s.index("    for decl in &checked.declarations")]+'    for d in &checked.declarations{check_row(d,shapes)?;}\n'+s[s.index("    if !checked.reads.is_empty()"):]
    s=s[:s.index("impl Collections {")]+ '#[path="lookup_input.rs"] mod lookup_input;\ninclude!("lookup.rs");\n'+s[s.index('include!("count.rs");'):]
    path.write_text(s)
    (src/"bindings.rs").replace(src/"collections/bindings.rs")
    with path.open("a") as f:f.write('\n#[path="bind_input.rs"] mod bind_input;\n')
