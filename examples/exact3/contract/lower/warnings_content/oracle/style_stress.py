"""Compare the adapter's complete entry and range API against Rust after a build."""
from check import env,work,oracle,library,run
from pathlib import Path
import json,shutil

assert library.join(work)==(work/"content.lsrk").read_text(), "run check.sh first"
d=work/"style"
d.mkdir(exist_ok=True)
tree=Path(env["RUST_TREE"]).resolve()
shutil.copyfile(tree/"contract/lower/src/warnings/text_styles.rs",d/"original.rs")
shutil.copyfile(oracle/"adapter/styles.inc",d/"styles.inc")
shutil.copyfile(oracle/"style_stress.rs",d/"stress.rs")
shutil.copyfile(work/"abi/content.rs",d/"api.rs")
libs={r["target"]["name"]:Path(f) for r in map(json.loads,(work/"artifacts.jsonl").read_text().splitlines())
      if r['reason']=='compiler-artifact' for f in r["filenames"] if f.endswith((".rlib",".so",".dylib"))}
args=['rustc','--edition=2021','-Cpanic=abort','-O','-Awarnings','stress.rs','-L','..','-lstatic=content',
      '--extern','contract_syntax='+str(libs['contract_syntax'])]
for directory in sorted({p.parent for p in libs.values()}):
    args+=['-L','dependency='+str(directory)]
run(args,d)
print(run(['./stress'],d),end='')
