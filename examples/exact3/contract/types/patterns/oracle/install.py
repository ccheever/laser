"""Install K-backed declarations in the disposable application tree."""
import shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for path in (oracle/"adapter").glob("*.rs"):shutil.copy(path,src)
    shutil.copy(oracle/"pa_input.rs",src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod pa;mod pa_input;\n")
    p=src/"persist.rs"
    if (oracle/"adapter/persist.rs").exists():
        reference=(original_src/"persist.rs").read_text()
        with p.open("a") as f:f.write("\n"+reference[reference.index("#[cfg(test)]"):])
    p=src/"match_arms.rs"
    if (oracle/"adapter/match_arms.rs").exists():
        reference=(original_src/"match_arms.rs").read_text()
        with p.open("a") as f:f.write("\n"+reference[reference.index("#[cfg(test)]"):])
