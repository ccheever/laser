"""Run from check.sh. Write the reports even when a suite fails."""
import json, os, re, subprocess, platform, shutil, sys, statistics, shlex
from pathlib import Path
from join import join
import decl, linker
import bypass as native
from link import prepare
from replay import cases,literal
from wasm import flags
from integration import stage,suites,count,resume
from concurrent.futures import ThreadPoolExecutor
from audit import verify

here=Path.cwd()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cli-projection'
timing_only='bench' in sys.argv
if timing_only:work=work/'bench'
work.mkdir(exist_ok=True,parents=True)
tree=Path(os.environ['RUST_TREE']).resolve()
cli=tree/'contract/cli'
os.environ.update(CARGO_MANIFEST_DIR=str(cli),CARGO_PROFILE_DEV_DEBUG='0')
laser=os.environ['LASER']
pin=os.environ.get('EXACT3_PIN') or (Path(os.environ['KPORT'])/'exact3-pin').read_text().strip()
evidence=dict(host=platform.platform(),compiler_pin=os.environ['K_PIN'],exact3_pin=pin,rungs={})
failed=[]

def clean(s):
    for a,b in [(laser,'$LASER'),(str(work),'$WORK'),(str(tree),'$RUST_TREE'),
                (str(here),'$GROUP'),(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')]:
        s=s.replace(a,b)
    return s

def run(rung,name,*args,cwd=work,required=True):
    args=list(map(str,args))
    cmd=clean(shlex.join(args))
    print(name,cmd[:140])
    env=None
    if args[:2]==[laser,'test']:
        env=linker.test_env(work,evidence['native_link'])
    r=subprocess.run(args,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(name+'.log')).write_text(r.stdout)
    rec=dict(command=cmd,cwd=clean(str(cwd)),exit=r.returncode)
    evidence['rungs'].setdefault(str(rung),{})[name]=rec
    if r.returncode:
        failed.append(name)
        print(r.stdout[-2500:])
        lines=r.stdout.splitlines()
        rec['failure']=clean('\n'.join(x[:350] for x in lines if x.startswith(('error','fatal runtime','    `-p ', '  -->')) or 'instructions exceed' in x or 'overflowed its stack' in x) or r.stdout[-1500:])
        if required:raise RuntimeError(name)
    return r.stdout

def compare(name,got):
    saved=Path('oracle')/name
    if '--record' in sys.argv:saved.write_text(got)
    assert got==saved.read_text(),name
    return len(got.splitlines())

def quote():
    code=(cli/'src/tests_json.rs').read_text()
    source=(cli/'tests/it/tests_decl.rs').read_text()
    names=sorted(set(re.findall(r'test \\"([a-zA-Z0-9 -]+)\\"',source)))
    assert names
    (work/'names.rs').write_text(json.dumps(names))
    (work/'quote.rs').write_text(Path('oracle/quote.rs').read_text()+code[code.index('fn q('):code.index('/// The tests')])
    run(2,'compile_quote','rustc','--edition=2024','-O','quote.rs')
    vectors=run(2,'harvest_quote','./quote')
    evidence['quote_vectors']=compare('quote.tsv',vectors)
    tests=''
    for i,line in enumerate(vectors.splitlines()):
        s,t=[bytes.fromhex(x) for x in line.split('\t')]
        tests+=f'''\npub fn test_cli_quote_{i}() -> bool:
	var a: FixedArray[u8, {len(t)}]=fixed_new()
	let n=cli_projection_quote(text: {literal(s)}, response: false, edit dst: a.as_mut_slice())
	if n!={len(t)} or not a.as_slice().eq_at(0, {literal(t)}): return false
	var b: FixedArray[u8, {len(t)-1}]=fixed_new()
	return cli_projection_quote(text: {literal(s)}, response: false, edit dst: b.as_mut_slice())==-1
'''
    return tests

def bench():
    raw=run(2,'timing','./harvest','bench')
    print(raw)
    evidence['samples']=raw.splitlines()
    for label in ('login','badge','prepared_login','prepared_badge'):
        pairs=[tuple(map(int,x.split()[:3])) for x in raw.splitlines() if x.endswith(' '+label+' ns_per_512')]
        assert len(pairs)==20
        def summary(col):
            ratios=sorted(p[col]/p[0] for p in pairs)
            return [round(x,3) for x in [statistics.median(ratios),ratios[2],ratios[-3]]]
        evidence[label]=dict(k_rust=summary(1),noise=summary(2))
        print(label,evidence[label])

def main():
    evidence['rustc_version']=run(2,'rustc','rustc','--version').strip()
    newest=sorted(Path('../../../base/snapshot').glob('[0-9]*'))[-1]
    for f in Path('vendor/base').glob('*.lsrk'):
        assert f.read_bytes()==(newest/f.name).read_bytes()
        print(f,newest.name)
    assert Path('vendor/base/SNAPSHOT').read_text().strip()==newest.name
    evidence['base']=newest.name
    run(2,'unicode_compile','rustc','--edition=2024','-O',here/'oracle/unicode.rs')
    assert run(2,'unicode_table','./unicode')==Path('vendor/loader/unicode.lsrk').read_text()
    src=join(work)
    declarations=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src,re.M)
    assert len(declarations)==len(set(declarations))
    evidence['joined_declarations']=len(declarations)
    out=run(1,'lean',laser,'build','projection.lsrk','--release','--lean','--static-lib','libprojection.a','--emit-abi','abi','--json')
    report=json.loads(out)
    assert report['ok'] and report['verification_mode']=='lean4'
    evidence['lean']=report
    evidence['residual']=report['lean_total']-report['lean_approved']
    artifacts=run(2,'reference','cargo','build','--offline','--locked','--release','--lib','--message-format=json',cwd=cli)
    names,bindings,harness=prepare(work,cli,artifacts)
    run(2,'bindings',*bindings)
    run(2,'link',*harness)
    harvest=run(2,'harvest','./harvest')
    plain,authored=map(int,re.search(r'direct tests_json (\d+) authored_json (\d+)',harvest).groups())
    evidence['test_cases']=len(names)
    for f in ('inputs','json','plans','aliases','limits'):
        path=f+'.tsv'
        evidence[f+'_vectors']=compare(path,(work/path).read_text())
    evidence['accepted']=sum(x.endswith('\tok') for x in (work/'inputs.tsv').read_text().splitlines())
    evidence['native_link']=linker.probe(work)
    print('native test linker',evidence['native_link'])
    evidence['declarations_replay']=decl.check(work,run,artifacts,(work/'inputs.tsv').read_text())
    assert evidence['declarations_replay']['refused']==evidence['inputs_vectors']-evidence['accepted']
    tests=quote()+''.join(cases(work))
    (work/'replay.lsrk').write_text(src+tests)
    out=run(2,'replay',laser,'test','replay.lsrk','--pilot-fuel','200000000','--json')
    print(out[:800])
    report=json.loads(out)
    assert report['ok'] and report['passed']>=tests.count('pub fn test_') and len(report['arms'])==3
    linker.tested(report,'replay.lsrk')
    evidence['replay']=report
    shutil.copy('oracle/wasm.js',work)
    shutil.copy('oracle/quote.tsv',work)
    evidence['wasm_build']=json.loads(run(1,'wasm_build',*flags(src)))
    evidence['wasm']=json.loads(run(2,'wasm','node','wasm.js'))
    assert evidence['wasm']['limits']==evidence['limits_vectors']
    bypass=[]
    for export in re.findall(r'@export_abi\s+pub fn cli_(\w+)\(',src):
        r=subprocess.run(['node','wasm.js',export],cwd=work,capture_output=True,text=True)
        assert r.returncode and 'AssertionError' in r.stderr,export
        bypass.append(export)
    evidence['rungs']['2']['bypass']=dict(command='node wasm.js <export>',refused=bypass)
    out=run(2,'generated','./harvest','generated')
    seed,total,bad,unknown=out.split()[1::2]
    assert int(total)==1_000_000
    evidence['generated']=dict(seed=seed,cases=int(total),invalid_utf8=int(bad),unknown=int(unknown))
    out=run(2,'mounts','./harvest','mounts')
    seed,total,hits=out.split()[1::2]
    assert int(total)>=1_000_000 and 0<int(hits)<int(total)
    evidence['mounts']=dict(seed=seed,cases=int(total),aliases=int(hits))
    assert min(plain,authored)>=evidence['json_vectors']
    evidence['direct_writers']={'fixed_tests_json':plain,'fixed_authored_json':authored,
                                'generated_per_writer':evidence['generated']['cases'],
                                'publication':'successful native destination and byte count'}
    bench()
    if not timing_only:
        controls=native.verify(work,run,bindings,harness)
        assert set(controls['refused'])=={'cli_'+n for n in bypass}
        evidence['rungs']['2']['native_bypass']=controls
        with ThreadPoolExecutor(max_workers=1) as pool:
            audit=pool.submit(verify,work)
            root=stage(work,tree)
            for name,cmd in suites():
                targets=[(name,root)]
                if name=='contract':targets.append(('control',tree))
                for key,cwd in targets:
                    result=run(3,key,*cmd,cwd=cwd,required=False)
                    if name=='contract':result+=resume(run,key,cwd,result)
                    evidence[key]=count(result)
                    if not evidence[key]['passed'] and key not in failed:failed.append(key)
                    print(key,{k:v for k,v in evidence[key].items() if k!='failures'})
                    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
            evidence['rungs']['2']['mutations']=audit.result()
        evidence['adapter_only_failures']=sorted(set(evidence['contract']['failures'])-set(evidence['control']['failures']))
    if failed:raise RuntimeError(failed)

try:
    main()
finally:
    Path('oracle/bench.json' if timing_only else 'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
