"""Test the copied CdBook owner through its generated Rust bindings."""
from pathlib import Path
import os, re, subprocess, tempfile
from focus import join

def run(*args):
    subprocess.run(args,check=True)

with tempfile.TemporaryDirectory() as d:
    root=Path(d)
    source=root/"owner.lsrk"
    source.write_text(join(["types.lsrk","due.lsrk","tickets.lsrk","charges.lsrk","owner.lsrk"]))
    run(os.environ["LASER"],"build",source,"--owner","CdBook","--release","--lean",
        "--emit-abi",root/"abi","--static-lib",root/"libowner.a")
    os.environ["CD_OWNER"]=str(root/"abi/owner.rs")
    rows=['assert_eq!(s.open(1,3),Ok(true));']
    for row in Path('oracle/state.txt').read_text().splitlines():
        if row.startswith('due '):
            j,at,k,index,a,t,i=map(int,re.findall(r'\d+',row))
            rows.append(f'assert_eq!(s.set(1,{j},{at},{k},{index}),Ok(true));')
            rows.append(f'assert_eq!(s.first_at(1),Ok({a}));')
            rows.append(f'assert_eq!(s.first_kind(1),Ok({t<<32|i}));')
    assert len(rows)==28
    probe=root/"probe.rs"
    probe.write_text(Path("oracle/session.rs").read_text().replace("    assert_eq!(s.issue", "\n".join(rows)+"\n    assert_eq!(s.issue"))
    run("rustc","--edition=2021",probe,"-L",root,"-lstatic=owner","-o",root/"probe")
    run(root/"probe")
