"""Install K-backed declarations in the disposable application tree."""
import shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for path in (oracle/"adapter").rglob("*.rs"):
        shutil.copy(path,src/path.relative_to(oracle/"adapter"))
    shutil.copy(oracle/"ho_input.rs",src)
    shutil.copy(oracle/"view.rs",src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod ho;mod ho_input;\n")
