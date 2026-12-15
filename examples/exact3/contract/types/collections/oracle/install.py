"""Replace covered collection entry points only in the disposable tree."""
import shutil

def install(src,group,original_src):
    for p in (group/"oracle/adapter").glob("*.rs"):shutil.copy(p,src)
    for p in (group/"oracle").glob("*_input.rs"):shutil.copy(p,src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod co;\n")
    path=src/"collections.rs"
    s=path.read_text()
    s=s[:s.index("impl Collections {")]+"""
#[path="bind_input.rs"] mod bind_input;
#[path="lookup_input.rs"] mod lookup_input;
#[path="window_input.rs"] mod window_input;
#[path="register_input.rs"] mod register_input;
include!("count.rs");
include!("lookup.rs");
include!("row.rs");
include!("windows.rs");
include!("register.rs");
#[path="write_input.rs"] mod write_input;
include!("write.rs");
#[path="place_input.rs"] mod place_input;
include!("place.rs");
"""+s[s.index("/// The width check"):]
    path.write_text(s)
    (src/"bindings.rs").replace(src/"collections/bindings.rs")
