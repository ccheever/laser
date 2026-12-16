"""Test the copied CdBook owner through its generated Rust bindings."""
from pathlib import Path
import os, re, subprocess, tempfile
from join import owner_source

def run(*args):
    subprocess.run(args,check=True)

with tempfile.TemporaryDirectory() as d:
    root=Path(d)
    source=root/"owner.lsrk"
    source.write_text(owner_source())
    run(os.environ["LASER"],"build",source,"--owner","CdBook","--release","--lean",
        "--emit-abi",root/"abi","--static-lib",root/"libowner.a")
    os.environ["CD_OWNER"]=str(root/"abi/owner.rs")
    rows=['assert_eq!(s.open(1,3),Ok(true));']
    for row in Path('oracle/state.txt').read_text().splitlines():
        if row.startswith('due '):
            j,at,k,index,a,t,i=map(int,re.findall(r'\d+',row))
            rows.append(f'assert_eq!(s.set(1,{j},{at},{k},{index}),Ok(true));')
            rows.append(f'assert_eq!(s.first_at(1),Ok({a}));')
            rows.append(f'assert_eq!(s.first_kind(1),Ok({t})); assert_eq!(s.first_id(1),Ok({i}));')
    assert len(rows)==28
    probe=root/"probe.rs"
    probe.write_text(Path("oracle/session.rs").read_text().replace("    assert_eq!(s.issue", "\n".join(rows)+"\n    assert_eq!(s.issue"))
    run("rustc","--edition=2021",probe,"-L",root,"-lstatic=owner","-o",root/"probe")
    run(root/"probe")

    # Exercise the same guards at a reachable capacity. Keep the full
    # owner run above so a change to the actual limit remains observable.
    code=owner_source()
    link=code.index('fn link_terminal(')
    source.write_text(code[:link]+code[link:].replace('2147483647','15'))
    run(os.environ["LASER"],"build",source,"--owner","CdBook","--release","--lean",
        "--emit-abi",root/"limit","--static-lib",root/"libbounded.a")
    probe.write_text('''include!("limit/owner.rs");
fn main() {
    let mut s=host::Session::new(1).unwrap();
    s.create(0).unwrap();
    for i in 0..15 { assert_eq!(s.link_terminal(0,i),Ok(true)); }
    assert_eq!(s.link_terminal(0,15),Ok(false));
    assert_eq!(s.terminal_count(0),Ok(15));
    assert_eq!(s.replace_terminal(0,b"12345",b"67890",b"12345",255,0,0),Ok(1));
    assert_eq!(s.replace_terminal(0,b"12345",b"67890",b"123456",255,0,0),Ok(2));
    assert_eq!(s.sample_len(0),Ok(15));
    s.destroy(0).unwrap();
}''')
    run("rustc","--edition=2021",probe,"-L",root,"-lstatic=bounded","-o",root/"limited")
    run(root/"limited")
