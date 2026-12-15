"""Regenerate oracle answers on the pinned sources, then check the joined library."""
import ast, collections, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from join import root, body, joined

env = os.environ
oracle = root / 'oracle'
tree = Path(env['RUST_TREE']).resolve()
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'transforms'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
cargo = ['cargo','test','--offline','--locked','-p','contract-lower']
def run(cmd, name, cwd=work, fail=False):
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work / (name+'.log')).write_text(p.stdout)
    if bool(p.returncode) != fail:
        print(p.stdout[-3500:])
        sys.exit(f'{name} returned {p.returncode}')
    return p.stdout

def harvest():
    ref = work / 'reference'
    if ref.exists(): shutil.rmtree(ref)
    shutil.copytree(tree, ref, dirs_exist_ok=True, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    src = ref / 'contract/lower/src'
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod vectors;\n')
    shutil.copyfile(oracle/'vectors.rs',src/'vectors.rs')
    shutil.copyfile(oracle/"trees.rs",src/"trees.rs")
    shutil.copyfile(oracle/"commands.rs",src/"commands.rs")
    (src/"tx_tree.rs").write_text((oracle/"adapter/tree.rs").read_text().replace("crate::projection","super::projection"))
    env["TRANSFORM_DETAILS"]=str(work/"reference-trees.txt")
    for path in [oracle/'typed.rs',oracle/'schema_cases.rs',oracle/'adapter/ty.rs',oracle/'adapter/schema.rs',oracle/'adapter/projection.rs']:
        shutil.copyfile(path,src/path.name)
    ctor=(src/'asserts.rs').read_text().split('let mut l = ',1)[1].split('\n    };',1)[0]
    (src/'lowerer.rs').write_text(ctor+'\n}')
    attrs=(src/'native.rs').read_text().split('#[cfg(test)]')[1].split('fn the_admission')[0]
    names=re.findall(r'for name in \[(.*?)\]',attrs,re.S)
    values=sorted(set(re.findall(r'"[^"]+"',''.join(names)))|{'"data-"','"gesture"','"hatch"','"unknown"','"focus"','"keydown"'})
    (src/'attr_inputs.rs').write_text('['+','.join(values)+']')
    tests = (src/'native.rs').read_text().split('fn the_admission_is_lowercase_pcen')[1]
    (src/'inputs.rs').write_text('['+','.join(re.findall(r'"[^"]*"',tests))+']')
    env['TRANSFORM_VECTORS'] = str(work/'vectors.tsv')
    run(cargo+['--lib','vectors::harvest_transforms'],'reference',ref)
    return (work/'vectors.tsv').read_text()

def lit(x):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(x))+'"'

def replay(raw):
    cases=collections.defaultdict(list)
    for line in raw.splitlines():
        tag,*a=line.split('\t')
        if tag=='tag':
            test=f'cl_is_module_tag({lit(a[0])})=={a[1]}'
        elif tag in ('chrome','a11y','swipe'):
            if tag=='swipe':
                labels='data rows props changed kept sizes message'
                fn='swipe'
            else:
                fn='edits'
                labels='data rows props ds rs chrome present expected message'
                if tag=='a11y': a[3:3]=['','']
                a.insert(5,str(tag=='chrome').lower())
            test='cl_tx_replay_'+fn+'('+', '.join(k+': '+(x if k in ('chrome','changed','present') else lit(x)) for k,x in zip(labels.split(),a))+')'
        elif tag=='bindings':
            labels='data rows attrs required supplied order written error'
            test='cl_tx_replay_bindings('+', '.join(k+': '+(x if k in ('supplied','written') else lit(x)) for k,x in zip(labels.split(),a))+')'
        elif tag=='attr':
            test=f'cl_tx_replay_attr(tag: {lit(a[0])}, name: {lit(a[1])}, left: {a[2]}, expected: {lit(a[3])})'
        elif tag=='type':
            test=f'cl_native_typed_fits(decl: {lit(a[0])}, ty: {lit(a[1])})=={a[2]} and cl_native_typed_receives(ty: {lit(a[1])}, decl: {lit(a[0])})=={a[3]}'
        elif tag=='case':
            test=f'cl_native_typed_names_case(decl: {lit(a[0])}, value: {lit(a[1])})=={a[2]}'
        elif tag=='schema':
            test=f'cl_tx_replay_schema(data: {lit(a[0])}, words: {lit(a[1])}, depth: {a[2]}, expected: {lit(a[3])})'
        elif tag in ('event','prop','used','command'):
            labels,n={'command':('data json fields nodes attrs declared call expected',5),'prop':('data rows tag name index yes',4),'event':('data args params name action code expected',4),'used':('data rows tags expected',4)}[tag]
            test='cl_tx_replay_'+tag+'('+', '.join(k+': '+(lit(x) if i<n or k=='expected' else x) for i,(k,x) in enumerate(zip(labels.split(),a)))+')'
        else:
            raise ValueError(line)
        cases[tag].append('  if not ('+test+'): return false\n')
    tests=(oracle/'replay.lsrk').read_text()+'\n'+(oracle/'tree_replay.lsrk').read_text()
    for tag,group in cases.items():
        for i in range(0,len(group),12):
            tests+=f'\npub fn test_cl_transforms_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            tests+=''.join(group[i:i+12])+'  return true\n'
    return tests,{k:len(v) for k,v in cases.items()}

def main():
    source = joined()
    (work/'transforms.lsrk').write_text(source)
    raw = (oracle/'vectors.tsv').read_text() if sys.argv[1:]==['replay'] else harvest()
    if sys.argv[1:]==['record']:
        (oracle/'vectors.tsv').write_text(raw)
    assert raw==(oracle/'vectors.tsv').read_text(), 'Rust answers drifted'
    tests,counts = replay(raw)
    if sys.argv[1:]==['replay']:
        (work/'trial.lsrk').write_text(source+tests)
        print(run([laser,'test','trial.lsrk'],'trial'))
        return
    build = ['build','transforms.lsrk','--release','--lean','--static-lib','libtransforms.a','--emit-abi','abi']
    native = run([laser,*build],'build')
    approved,sites = map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',native).groups())
    (work/'suite.lsrk').write_text(source+tests)
    parity = run([laser,'test','suite.lsrk'],'parity')
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',parity).groups())
    assert passed==total and total>0 and '3-arm parity' in parity
    print(counts,parity[-200:],flush=True)
    mutations=[('initial or not joined','initial or joined')]
    for i,(before,after) in enumerate(mutations):
        assert body().count(before)==1
        (work/'fault.lsrk').write_text(source.replace(before,after)+tests)
        log=run([laser,'test','fault.lsrk'],f'fault{i}',fail=True)
        assert 'FAIL test_cl_transforms_' in log
    suite=tests.replace('pub fn test_', '@export_abi\npub fn test_')
    (work/'wasm.lsrk').write_text(source+suite)
    exports=re.findall(r'pub fn (test_cl_\w+)',suite)
    run([laser,'build','wasm.lsrk','--release','--lean','--target=wasm32',
         *[x for f in exports for x in ('--wasm-export','laser_'+f)]],'wasm')
    run(['node',oracle/'wasm.js',str(total)],'node')
    port=Path(env['KPORT'])
    ev=dict(pins=dict(compiler=env['K_PIN'],exact3=(port/'exact3-pin').read_text().strip()),
            compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
            rust=run(['rustc','--version'],'rust',tree).strip(),host=platform.platform(),
            joined_sha256=hashlib.sha256(source.encode()).hexdigest(),
            vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
            rung1=dict(commands=['laser '+' '.join(build),'laser build wasm.lsrk --release --lean --target=wasm32 --wasm-export laser_test_cl_transforms_*'],
                       approved=approved,residual=sites-approved),
            rung2=dict(commands=[' '.join(cargo)+' --lib vectors::harvest_transforms','laser test suite.lsrk','laser test fault.lsrk','node oracle/wasm.js '+str(total)],
                       cases=counts,passed=passed,wasm=total,mutations_refused=len(mutations)))
    (root/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')

if __name__=='__main__':
    main()
