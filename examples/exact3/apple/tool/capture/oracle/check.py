import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['CAP'])
laser = os.environ['LASER']
sys.path.append(str(root.parent/'oracle'))
import url_check, compiler_guard, project, results, generate, trace, more, faults as seeds, controls, schema_check, schema_cache

def run(args, cwd=work):
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if p.returncode:
        print(p.stdout[-2200:])
        p.check_returncode()
    return p.stdout

def source():
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    code = '\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
    imports = re.findall('^from .*$', code, re.M)
    return '\n'.join(imports)+'\n'+project.dependencies(code)+re.sub('^from .*$', '', code, flags=re.M)

def benchmark():
    folder = Path(os.environ['RUST_TREE'])/'apple/tool/src/build'
    def lines(name,a,b):
        return ''.join((folder/(name+'.rs')).read_text().splitlines(True)[a-1:b])
    # Compile the original emitter and use the same fixed root on both sides.
    harness = (lines('captured_inputs',3,7)+lines('swift_link',1068,1076)
        +'fn root()->PathBuf { PathBuf::from("workspace") }\n'
        +'mod sharing { use super::*;\n'+lines('sharing',40,105)+'}\n'
        +Path('oracle/reference.rs').read_text())
    import random, statistics
    harness +=Path('oracle/bench.rs').read_text()
    (work/'bench.rs').write_text(harness)
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=capture','-o','bench'])
    rows = [list(map(int,l.split())) for l in run([work/'bench']).splitlines()]
    rng = random.Random(42)
    ratios = [b/a for a,b,*_ in rows]
    med = statistics.median
    ci = sorted(med(rng.choices(ratios,k=len(rows))) for _ in range(5000))
    result = dict(workload='captured sharing, 2048 calls',columns='rust_ns k_ns control_ns rust_allocs k_allocs rust_bytes k_bytes',
                  rows=rows,median=med(ratios),interval95=[ci[125],ci[4874]],noise=med(c/a for a,b,c,*_ in rows))
    print(json.dumps(result))
    Path('baseline.json').write_text(json.dumps(result,indent=2)+'\n')

def compile_k(code, flags):
    (work/'capture.lsrk').write_text(code)
    args = ['build','capture.lsrk','--release','--lean']+flags
    log = run([laser]+args)
    match = re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',log)
    a,n = [int(v) for v in match.groups() if v]
    return dict(command='laser '+' '.join(args),approved=a,residual=n-a)

def check_reference():
    from workspace import prepare
    from harvest import harvest
    prepare()
    if harvest()!=Path('oracle/vectors.tsv').read_text():
        raise ValueError('Rust vectors changed. Compare actual.tsv to the committed cases.')
    if trace.trace()!=Path('oracle/attach.tsv').read_text(): raise ValueError('clipboard trace changed')
    if more.more()!=Path('oracle/more.tsv').read_text(): raise ValueError('link reference changed')

def link_checks():
    from suites import suites,extended,grants
    from adapter.install import install
    from adapter.bypass import probe
    results.save('arguments',trace.linked())
    results.join()
    for label in ('stock','adapted'):
        if label=='adapted': install()
        results.save(label,suites(label))
        results.worker(label)
        extended(label)
    results.save('grants',grants())
    results.save('bypass',probe())
    return results.summary()

def fixed(code):
    data=''.join(Path('oracle/'+name+'.tsv').read_text() for name in ['vectors','attach','more'])
    result=results.replay_native(code,data)
    result['clipboard_provider']=schema_check.check()
    result['url']=url_check.fixed()
    print(result,flush=True)
    return result

def main():
    mode=sys.argv[1:]
    if mode not in [[],['bench'],['build'],['replay'],['resident']]:
        raise SystemExit('usage: ./check.sh [build|bench|replay|resident]')
    pin=compiler_guard.identity()
    code=source()
    native=compile_k(code,['--static-lib','libcapture.a','--emit-abi','abi'])
    native['clipboard_provider']=schema_check.compile_provider()
    native['url']=url_check.build()
    print(native,flush=True)
    if mode==['build']: return
    if mode==['resident']:
        from resident import confirm
        return confirm()
    if mode==['bench']: return benchmark()
    if mode==['replay']: return fixed(code)
    check_reference()
    parity=fixed(code)
    generated=generate.generated()
    generated['attach']=trace.matrix()
    generated['url']=url_check.check()
    print(generated,flush=True)
    faults=controls.survivors(work,code,root,seeds.legacy())
    faults["compiler"]=os.environ["K_PIN"]
    faults["requests"]=seeds.sweep("requests")
    faults['clipboard_provider']=schema_cache.verified()
    faults['url']=seeds.sweep('url')
    print('Mutation results',faults['seeded'],faults['requests']['refused'],faults['url']['refused'],flush=True)
    integration=link_checks()
    compiler_guard.verify(pin)
    report(pin,native,parity,generated,faults,integration)

def report(pin,native,parity,generated,faults,integration):
    import csv,hashlib
    from workspace import original
    inventory=list(csv.DictReader(Path('coverage.csv').open()))
    assert len(inventory)==len(set(r['rust_path'] for r in inventory))==7
    for row in inventory:
        path=original/row['rust_path']
        assert int(row['rust_lines'])==len(path.read_bytes().splitlines()),path
        for k in row['k_paths'].split(): assert Path(k).is_file()
    snapshot=max(p for p in Path('../../../base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    base_files=sorted(Path('vendor/schema/vendor/base').glob('*.lsrk'))
    assert base_files
    for file in base_files:
        assert (snapshot/file.name).read_bytes()==file.read_bytes(), file
        print(file,'matches base',snapshot.name)
    assert (snapshot/'text.lsrk').read_bytes()==Path('../vendor/base/text.lsrk').read_bytes()
    assert Path('vendor/site.lsrk').read_text() in Path('../vendor/engine/core_plan/types.lsrk').read_text()
    print('Lead text provider matches base',snapshot.name)
    result=dict(**pin,exact3_pin=os.environ['EXACT3_PIN'],rustc=run(['rustc','--version']).strip(),
                host=platform.platform(),base=snapshot.name,
                rung1=native,rung2=dict(reference='cargo test --offline --locked -p exact-apple-tool --lib capture_reference::capture_reference',
                replay=parity,generated=generated,mutations=faults),integration=integration,
                coverage=inventory)
    import collections
    result['rungs']=dict(collections.Counter(r['rung'] for r in inventory))
    result['rung2']['reference_rows']={name:len(Path('oracle/'+name+'.tsv').read_text().splitlines()) for name in ['vectors','attach','more']}
    result['integration']['complete']=False
    result['source_sha256']=hashlib.sha256((source()+schema_check.schema.source()+Path('oracle/url.lsrk').read_text()).encode()).hexdigest()
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')

if __name__=='__main__': main()
