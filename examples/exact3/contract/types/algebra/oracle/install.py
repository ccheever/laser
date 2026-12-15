"""Install only the algebra replacement modules in a disposable type crate."""
import re,shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for p in (oracle/"adapter").glob("*.rs"):
        shutil.copy(p,src/p.name)
    shutil.copy(oracle/"length_input.rs",src)
    shutil.copy(oracle/"ty_input.rs",src)
    shutil.copy(oracle/"tag_input.rs",src)
    shutil.copy(oracle/"enum_input.rs",src)
    tagged="tagged_enums.rs"
    original=(original_src/tagged).read_text()
    marker="#[test]\nfn mixed_cycles_follow_resolved_field_types()"
    assert original.count(marker)==1
    with (src/tagged).open("a") as f:f.write("\n"+original[original.index(marker):])
    lib=src/"lib.rs"
    marks="id_prints: Arc<std::sync::Mutex<std::collections::BTreeSet<Span>>>"
    assert lib.read_text().count(marks)==1
    lib.write_text(lib.read_text().replace(marks,"id_prints: Arc<std::sync::Mutex<Vec<u32>>>"))
    limit=re.search(r"const CT_AG_LIMIT: u32=(\d+)",(group/"bounds.lsrk").read_text())[1]
    with (src/"bounds.rs").open("a") as f:f.write(f"\n/// Maximum nesting of a value.\npub const MAX_TYPE_DEPTH:u32={limit};\n")
    with (src/"lib.rs").open("a") as f:f.write("\nmod ag;\n")
