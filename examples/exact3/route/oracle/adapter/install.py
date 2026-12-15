"""Install only in the disposable integration copy. Unit test tails stay byte-identical."""
import os,re,shutil
from pathlib import Path
S=Path(os.environ["S"])
src=Path(os.environ["R"])/"route/src"
dst=S/"integration/route/src"
here=Path(__file__).parent
lib=(src/"lib.rs").read_text().splitlines(keepends=True)
# Borrow the exact record declarations and serde/trait glue, dropping the
# original Params algorithms, Entry implementation and all business modules.
(dst/"types.rs").write_text("".join(lib[51:60]+lib[103:229]+lib[242:]))
project=(src/"project.rs").read_text()
types=re.findall(r'(?ms)^#\[derive\([^\n]*\)\]\npub (?:struct|enum) \w+ \{.*?^\}',project)
assert len(types)==8,len(types)
(dst/"geometry.rs").write_text("\n".join(types)+'\npub const PLACEHOLDER_VISIT_BIT:u64=1<<63;\n')
for name,first in [("table",889),("project",577),("location",20)]:
    tests="".join((src/(name+".rs")).read_text().splitlines(keepends=True)[first-1:])
    assert tests.startswith(("#[test]","#[cfg(test)]"))
    prefix=(here/"project.rs").read_text() if name=="project" else "use super::*;\n"
    (dst/(name+".rs")).write_text(prefix+"\n"+tests)
shutil.copyfile(here/"lib.rs",dst/"lib.rs")
(dst/"router.rs").unlink(missing_ok=True)
shutil.copyfile(S/"native/route.rs",dst/"route.rs")
(dst.parent/"build.rs").write_text('''fn main(){
    let dir=std::env::var("S").unwrap();
    println!("cargo:rerun-if-changed={dir}/libroute_k.a");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=route_k");
}
''')
