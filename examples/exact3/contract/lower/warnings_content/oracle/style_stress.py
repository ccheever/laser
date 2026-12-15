"""Compare entry, range and lookup on the original TextStyles map."""
from pathlib import Path
import json,shutil,re

def compare(run,tree,work,oracle):
    d=work/"style"
    d.mkdir(exist_ok=True)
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
    result=run(['./stress'],d)
    print(result.strip(),flush=True)
    inserts,lookups,scans,keys=map(int,re.findall(r'\d+',result))
    assert inserts>=5000 and lookups==2*inserts and scans==inserts and 0<keys<inserts
    return dict(inserts=inserts,lookups=lookups,scans=scans,keys=keys,seed=813)

if __name__=='__main__':
    from check import env,work,oracle,library,run
    assert library.join(work)==(work/"content.lsrk").read_text(), "run check.sh first"
    compare(run,Path(env["RUST_TREE"]).resolve(),work,oracle)
