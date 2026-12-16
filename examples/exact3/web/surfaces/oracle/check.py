from modules import module_tests
import measure, control, heads, link, publish, integrate, mutations, verify, tempfile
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
    assert P('oracle/publish.tsv').read_text()==vectors
    blocks=run(exe).split('---\n')
    assert len(blocks)==3
    for name,data in zip(['template','modules','heads'],blocks):
        path=P('oracle/'+name+'.tsv')
        assert path.read_text()==data,name
    evidence['reference']='cargo build --offline --locked -p exact-static-web --message-format=json + rustc -O reference.rs'
    return libs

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
    return '\n'.join(tests)+P('oracle/misuse.lsrk').read_text()+'\n'+P('oracle/windows.lsrk').read_text()+'\n'+P('oracle/headparts.lsrk').read_text()

def test(src,tests):
    f=d/'replay.lsrk'
    f.write_text(src+'\n'+tests)
    r=json.loads(run(laser,'test',f,*mutations.TEST_FLAGS))
    mutations.complete(r,f)
    print(str(r)[:500],flush=True)
    assert r['ok'] and r['passed'] and not r['fuel_exhausted']
    return r

def save(name):
    path=d/name
    path.write_text(json.dumps(evidence,indent=2)+'\n')
    print('Wrote',path,flush=True)

def main():
    global d
    if mode=='p2-auth':
        import p2_auth
        p2_auth.check()
        return
    if mode in ('mutate','audit'):
        mutations.campaign(d,mode,sys.argv[2:])
        return
    if mode=='rerun':
        mutations.rerun(d,sys.argv[2])
        return
    if mode=='verify-audit':
        for path in sys.argv[2:] or ['audit-payload.json']:
            mutations.verify_record(P(path))
        return
    if mode=='check':
        # Per-file sweep records hold while their inputs are unchanged.
        for path in sorted(P('.').glob('audit-*.json')):
            if 'file_inputs' in json.loads(path.read_text()):
                mutations.verify_record(path)
    if mode in ('mutant','probe'):
        tmp=tempfile.TemporaryDirectory(dir=d)
        d=P(tmp.name)
    from join import join
    src=join(d)
    if mode=='bench':
        verify.native(d,laser,src)
        stream=(tree/'web/src/sdui/stream.rs').read_text()
        body=stream[stream.index('pub fn emit_deferred_slot_template'):stream.index('fn escape_attr')]
        module=(tree/'web/src/sdui.rs').read_text()
        publisher=(tree/'web/src/sdui/publish.rs').read_text()
        body+=module[module.index('pub fn emit_module_js'):module.index('/// Compresses')]
        body+=publisher[publisher.index('pub(crate) fn rewrite_dynamic_styles_to_cssom'):publisher.index('fn rehash_region')]
        (d/'bench.rs').write_text(body+P('oracle/bench.rs').read_text())
        run('rustc','-O','--edition=2021',d/'bench.rs','-L',d,'-lstatic=surfaces','-o',d/'bench')
        # getrusage of a fresh process isolates the benchmark from the compilers.
        driver="import subprocess,resource,sys;subprocess.run([sys.argv[1]],check=True);print('maxrss',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)"
        raw=run(sys.executable,'-c',driver,d/'bench')
        print('workload iterations rust_ns k_ns rust_control_ns rust_capacity k_capacity')
        print(raw,end='')
        from statistics import median
        for name in ['template','module','cssom']:
            rows=[list(map(int,row.split()[1:])) for row in raw.splitlines() if row.startswith(name+' ')]
            assert len(rows)==7
            ratios=[100*(r[2]/r[1]-1) for r in rows]
            noise=[100*abs(r[3]/r[1]-1) for r in rows]
            print(name,'K change percent median min max, median absolute Rust control change',*[round(x,2) for x in [median(ratios),min(ratios),max(ratios),median(noise)]])
        return
    tests=replay()+'\n'+module_tests(lit)+'\n'+'\n'.join(heads.tests(lit))+'\n'+'\n'.join(heads.parts(lit))+'\n'+'\n'.join(publish.tests(lit))+'\n'+'\n'.join(measure.tests(lit))
    if mode in ('mutant','probe'):
        mutations.probe(d,laser,src+'\n'+tests)
        if mode=='probe': return
    if mode in ('check','differential','mutant'):
        evidence['rustc']=run('rustc','--version').strip()
        libs=harvest()
    r=test(src,tests)
    evidence['replay']=dict(command='laser test replay.lsrk '+' '.join(mutations.TEST_FLAGS),passed=r['passed'],arms=r['arms'],vectors={f.stem:len(f.read_text().splitlines()) for f in P('oracle').glob('*.tsv')})
    if mode=='replay': return
    evidence['rung1']=verify.native(d,laser,src)
    if shutil.which('wasm-ld'):
        evidence['wasm']=verify.wasm(d,laser,'surfaces','web_')
        evidence['wasm_replay']=verify.wasm(d,laser,'replay','test_web_')
        assert evidence['wasm_replay']['passed']==r['passed']
    else:
        evidence['wasm']=evidence['wasm_replay']={'not_run':'wasm-ld unavailable'}
        print('Wasm not run (wasm-ld unavailable)',flush=True)
    evidence['seeds']=mutations.seeded(d,laser)
    if mode=='portable': return
    evidence['generated']=verify.generated(d,laser,src,tree,libs)
    evidence['adapter_probe']=verify.adapter_probe(d,tree,libs)
    evidence['lead_join']=verify.lead_join(d,laser)
    save('differential.json')
    if mode in ('differential','mutant'):
        return
    import p2_auth
    evidence['p2_auth']=p2_auth.check(d)
    evidence['integration']=integrate.full(d,tree)
    evidence['control']=control.diagnostic(d,tree,evidence['integration'])
    control.compare_locations(d,evidence['control'])
    evidence['matches_stock']=control.compare_failures(evidence['integration'],evidence['control'])
    save('evidence.json')
    assert evidence['matches_stock'], 'incomplete suites or failures differing from stock Rust'

main()
