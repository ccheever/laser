"""Replace the entire Rust implementation in a scratch copy."""
import shutil

def install(src,group,original_src):
    for f in (group/"oracle/adapter").glob("*.rs"):shutil.copy(f,src)
    shutil.copy(group/"oracle/schema_input.rs",src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod dt; mod schema_input;\n")
