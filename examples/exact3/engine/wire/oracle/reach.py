"""Require every adapter binding to be reached by a Rust control test."""
import json, os, re, shutil, subprocess, sys
from pathlib import Path

mode,name,pkg=sys.argv[1:]
src=Path(os.environ["EXACT3_DIR"])/pkg/"oracle"/"reach.rs"
test=Path(pkg)/'tests'/'k_reach.rs'
test.parent.mkdir(exist_ok=True)
shutil.copyfile(src,test)
package=dict(wire='exact-engine-wire',op='exact-op',style='exact-style-api',stdlib='exact-stdlib')[name]
# Derive the complete call list from the adapter, including generated Rust templates.
adapter=src.parent/"adapter"
entries=sorted({entry for path in adapter.iterdir() if path.suffix in {".py",".rs"}
                for entry in re.findall(r"\b("+name+r"_\w+)\s*\(",path.read_text())})
assert set(entries)==set(src.read_text().splitlines()[0].removeprefix("// ").split()),entries
assert entries and all(s.startswith(name+'_') for s in entries)
work=Path(os.environ["K_WORK"])/name
abi=work/(name+'.rs')
if mode=='control' and name=='style':
    # The reference has no dev dependencies or tests of its own.
    with (Path(pkg)/"Cargo.toml").open('a') as f:
        f.write('\n[dev-dependencies]\nserde_json="1"\n')
    subprocess.run(["cargo","metadata","--offline","--format-version","1"],stdout=subprocess.DEVNULL,check=True)
if mode=='adapter':
    original=abi.read_text()
    updated=original
    for func in entries:
        guard=('\\nif std::env::var("K_BYPASS").as_deref()==Ok("'+func+'") { '
               'eprintln!("bypass '+func+'"); return Err(LaserError::Fail(901)); }')
        updated,n=re.subn(r'(pub fn '+func+r'\([^{]+\{)',r'\1'+guard,updated)
        assert n==1,(func,n)
        discard=('if std::env::var("K_DISCARD").as_deref()==Ok("'+func+'") { '
                 'eprintln!("discard '+func+'"); return Ok(Default::default()); }\n')
        updated,n=re.subn(r'(pub fn '+func+r'\([^}]*?\{[\s\S]*?)(?=    Ok\(out_ret\))',
                          lambda match: match[1]+discard,updated)
        assert n==1,(func,n)
    abi.write_text(updated)
try:
    cmd=['cargo','test','--release','--offline','--locked','-p',package,'--test','k_reach',
         '--no-run','--message-format=json-render-diagnostics']
    artifacts=[json.loads(s) for s in subprocess.check_output(cmd,text=True).splitlines()]
    binary,=[a['executable'] for a in artifacts if a.get('executable') and a['target']['name']=='k_reach']
    result=subprocess.check_output([binary,'--nocapture'],stderr=subprocess.STDOUT,text=True)
    assert '1 passed' in result,result
    if mode=='adapter':
        print('Adapter entries',len(entries))
        for func in entries:
            for fault in ('bypass','discard'):
                env=dict(os.environ)
                env['K_'+fault.upper()]=func
                r=subprocess.run([binary,'--nocapture'],env=env,capture_output=True,text=True)
                assert r.returncode and fault+' '+func in r.stderr and '1 failed' in r.stdout,(func,r)
                print('Rejected',fault,'of',func)
finally:
    test.unlink()
    if mode=='adapter': abi.write_text(original)
