"""Install K-backed declarations in the disposable application tree."""
import shutil

def install(src,group,original_src):
    oracle=group/"oracle"
    for path in (oracle/"adapter").rglob("*.rs"):
        shutil.copy(path,src/path.relative_to(oracle/"adapter"))
    shutil.copy(oracle/"dr_input.rs",src)
    with (src/"lib.rs").open("a") as f:f.write("\nmod dr;mod dr_input;\n")
    lib=src/"lib.rs"
    code=lib.read_text()
    def replace(start,end,file):
        nonlocal code
        i=code.index(start)
        j=code.index(end,i+len(start))
        code=code[:i]+f'include!("{file}.rs");\n\n'+code[j:]
    replace('impl Scope {',"/// The inferred types of one component",'dr_scope')
    code=code.replace("write_ids: Vec<(Span, u32)>","write_ids: Vec<u32>")
    lib.write_text(code)
