from modules import module_tests
import heads, link, publish, integrate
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
    sample=re.search(r'let sample = (.*);',(web/'src/sdui.rs').read_text())[1]
    code='use exact_static_web::sdui::{*,stream::*,webview::*};\nconst SAMPLE:&str='+sample+';\n'
    code+=fixtures+heads.fixtures(stream)+P('oracle/heads.rs').read_text()
    code+=P('oracle/modules.rs').read_text()+P('oracle/template.rs').read_text().replace('fn main()', 'fn templates()')
    code+='fn main(){templates();println!("---");modules();println!("---");heads();}'
    libs=link.libraries(tree)
    exe=link.compile_rs(d,libs,'reference',code)
    private=link.compile_rs(d,libs,'publisher',publish.reference(tree))
    vectors=run(private)
    if mode=='record': P('oracle/publish.tsv').write_text(vectors)
    assert P('oracle/publish.tsv').read_text()==vectors
    for name,data in zip(['template','modules','heads'],run(exe).split('---\n')):
        path=P('oracle/'+name+'.tsv')
        if mode=='record': path.write_text(data)
        assert path.read_text()==data,name
    evidence['reference']='cargo build --offline --locked -p exact-static-web --message-format=json + rustc -O reference.rs'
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
    from join import join
    src=join(d)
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
    tests=replay()+'\n'+module_tests(lit)+'\n'+'\n'.join(heads.tests(lit))+'\n'+'\n'.join(publish.tests(lit))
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
