from modules import module_source, module_tests
import json, os, platform, re, shutil, subprocess as sp, sys
from pathlib import Path as P

env=os.environ
d=P(env['TMPDIR']).resolve()
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
tree=P(env.get('RUST_TREE','.')).resolve()
evidence=dict(host=platform.platform(),compiler=env['K_PIN'],rust=env['EXACT3_PIN'])

def run(*args,**kwargs):
    p=sp.run(args,text=True,stdout=sp.PIPE,**kwargs)
    if p.returncode:
        print(p.stdout[:3000],file=sys.stderr)
        p.check_returncode()
    return p.stdout

def harvest():
    web=tree/'web'
    stream=(web/'src/sdui/stream.rs').read_text()
    p2=(web/'tests/llp1184_web_p2.rs').read_text()
    pairs=re.findall(r'emit_deferred_slot_template\(\s*("[^"]+"),\s*("(?:\\.|[^"\\])*")',stream+p2)
    payloads=p2.split('for payload in [')[-1].split('] {')[0]
    pairs.extend(('"s1"',x) for x in re.findall(r'"[^"]*"',payloads))
    assert len(pairs)==8,pairs
    fixtures='fn fixtures(){'+''.join('case('+a+','+b+');' for a,b in pairs)+'}'
    oracle=stream[stream.index('pub fn emit_deferred_slot_template'):stream.index('fn escape_attr')]
    f=d/'oracle.rs'
    f.write_text(oracle+fixtures+(P('oracle/template.rs')).read_text())
    run('rustc','--edition=2021','-O',f,'-o',d/'oracle')
    vectors=run(d/'oracle')
    module=module_source(web)+P('oracle/modules.rs').read_text()
    f.write_text(module+P('oracle/template.rs').read_text().split('fn case')[0]+'fn main(){modules()}')
    run('rustc','--edition=2021','-O',f,'-o',d/'module')
    module_rows=run(d/'module')
    if mode=='record': P('oracle/modules.tsv').write_text(module_rows)
    assert module_rows==P('oracle/modules.tsv').read_text()
    path=P('oracle/template.tsv')
    if mode=='record': path.write_text(vectors)
    assert path.read_text()==vectors
    evidence['reference']='rustc -O verbatim template body, stream and P2 fixtures'

def lit(x):
    return 'b"'+''.join('\\x%02x'%c for c in bytes.fromhex(x))+'"'

def replay():
    tests=[]
    for i,row in enumerate(P('oracle/template.tsv').read_text().splitlines()):
        slot,body,code,expected=row.split('\t')
        tests.append(f'''pub fn test_web_surfaces_template_{i}() -> bool:
\tvar buf: FixedArray[u8,256]=fixed_new()
\tlet n=web_emit_deferred_slot_template(slot: {lit(slot)}, html: {lit(body)}, edit dst: buf.as_mut_slice())
\tif n!={code}: return false
\tvar size=n
\tif n<0: size=web_surfaces_error(code: n, edit dst: buf.as_mut_slice())
\treturn size=={len(expected)//2} and buf.as_slice().eq_at(0,{lit(expected)})
''')
    return '\n'.join(tests)+P('oracle/misuse.lsrk').read_text()

def test(src,tests):
    f=d/'replay.lsrk'
    f.write_text(src+'\n'+tests)
    r=json.loads(run(laser,'test',f,'--json','--pilot-fuel','200000000'))
    print(str(r)[:500],flush=True)
    assert r['ok'] and r['passed'] and not r['fuel_exhausted']
    return r['passed']

def main():
    for f in P('vendor/base').glob('*.lsrk'):
        snap=sorted(P('../../base/snapshot').glob('[0-9]*'))[-1]
        assert f.read_bytes()==(snap/f.name).read_bytes()
        print(f.name,snap.name)
        shutil.copy(f,d)
    src='from "text.lsrk" import base_validate, base_scalar, base_whitespace\n'
    src+='\n'.join(re.sub('^from .*','',p.read_text(),flags=re.M) for p in sorted(P('.').glob('*.lsrk')))
    if mode=='bench':
        import resource
        stream=(tree/'web/src/sdui/stream.rs').read_text()
        body=stream[stream.index('pub fn emit_deferred_slot_template'):stream.index('fn escape_attr')]
        (d/'bench.rs').write_text(body+P('oracle/bench.rs').read_text())
        run('rustc','-O','--edition=2021',d/'bench.rs','-L',d,'-lstatic=surfaces','-o',d/'bench')
        # getrusage of a fresh process isolates the benchmark from the compilers.
        driver="import subprocess,resource,sys;subprocess.run([sys.argv[1]],check=True);print('maxrss',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)"
        print(run(sys.executable,'-c',driver,d/'bench'))
        return
    if mode!='replay':
        evidence['rustc']=run('rustc','--version').strip()
        harvest()
    tests=replay()+'\n'+module_tests(lit)
    evidence['replay']=dict(command='laser test replay.lsrk --json --pilot-fuel 200000000',passed=test(src,tests))
    if mode=='replay': return
    f=d/'surfaces.lsrk'
    f.write_text(src)
    cmd=[laser,'build',f,'--lean','--release','--json']
    r=json.loads(run(*cmd,'--static-lib',d/'libsurfaces.a','--emit-abi',d/'abi'))
    assert r['ok']
    evidence['rung1']=dict(command='laser build surfaces.lsrk --lean --release --static-lib libsurfaces.a --emit-abi abi',approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
    P('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

main()
