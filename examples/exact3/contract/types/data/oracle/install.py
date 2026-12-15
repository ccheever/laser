"""Install the current provider in the scratch crate."""
import shutil

def install(src,group,original_src):
    for f in (group/"oracle/adapter").glob("*.rs"):shutil.copy(f,src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod dt;\n")
    path=src/"static_data.rs"
    s=path.read_text()
    path.write_text(s[:s.index("struct JsonParser")]+ 'include!("json_reader.rs");\n'+s[s.index("/// Compile-time pure constant"):])
