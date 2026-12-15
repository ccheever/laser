"""Install K-backed declarations in the disposable application tree."""
import shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for path in (oracle/"adapter").rglob("*.rs"):
        shutil.copy(path,src/path.relative_to(oracle/"adapter"))
    shutil.copy(oracle/"cp_input.rs",src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod cp;mod cp_input;\n")
    # Keep the four inline tests and their original thread-local counter.
    original=(original_src/"component.rs").read_text()
    tests=original[original.index("#[cfg(test)]"):original.index("/// Check one component,")]
    assert tests.count("#[test]")==4
    with (src/"component.rs").open("a") as f:f.write("\n"+tests)
