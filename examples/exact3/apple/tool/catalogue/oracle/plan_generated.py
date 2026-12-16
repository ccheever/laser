"""Drive generated streams through the actual joined K ABI."""
from pathlib import Path
import json
import os
import hashlib
import shutil
import subprocess


def compare(folder,reference):
    # Keep check_compiler_inputs intact except for the trace sites used by
    # harvest. Supply deterministic completions at the file and visit edges.
    s=(reference/"plan_reference.rs").read_text()
    s=s[:s.index("fn trace(")]+s[s.index("fn cargo_messages("):s.index("fn main()")]
    for name,body in [
        ("read_record",'''fn read_record(record:&Path,_build:&Path)->Result<String> {
    Ok(CONTENT.with(|v| {
        let saved=v.borrow();
        if record.ends_with("stdout") || record.ends_with("output") {saved.1.clone()} else {saved.0.clone()}
    }))
}'''),
        ("check_path",'''fn check_path(_path:&Path,_build:&Path,_covers:&impl Fn(&Path)->bool)->Result<()> {Ok(())}''')]:
        start=s.index("fn "+name+"(")
        s=s[:start]+body+s[s.index("\n}",start)+2:]
    rust=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    begin=rust.index("fn archive_fresh(")
    s+="\n"+rust[begin:rust.index("\n}",begin)+2]+"\n"
    (folder/"audit_functions.rs").write_text(s)
    shutil.copyfile(Path(__file__).with_suffix(".rs"),folder/"plan_generated.rs")
    lib=reference/"cargo/debug"
    locations=sorted({p.parent for p in lib.rglob("*.rlib")})
    search=[arg for d in locations for arg in ("-L","dependency="+str(d))]
    cmd=["rustc","--edition=2021","-O","plan_generated.rs","-L.","-lstatic=at",*search,
         "--extern","serde_json="+str(lib/"libserde_json.rlib"),"-o","plan_generated"]
    subprocess.run(cmd,cwd=folder,check=True)
    n=int(subprocess.check_output([folder/"plan_generated"],cwd=folder,text=True))
    assert n>=1_000_000
    def sha(f):return hashlib.sha256(f.read_bytes()).hexdigest()
    return dict(cases=n,freshness_cases=n,freshness_seed="8e0c5f71b633cf02",seed="b70e83a5cc191112",rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
                digests={p:sha(folder/p) for p in ["apple_join.lsrk","abi/apple_join.rs","libat.a","audit_functions.rs","plan_generated.rs"]})
