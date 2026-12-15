"""Regenerate oracle answers on the pinned sources, then check the joined library."""
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from join import root, body, joined, stage, snapshots

env = os.environ
oracle = root / 'oracle'
tree = Path(env['RUST_TREE']).resolve() if env.get('RUST_TREE') else None
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'transforms' / 'final'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
stage(work)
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
    (src/"chrome_input.rs").write_text((oracle/"adapter/chrome_input.rs").read_text().replace("crate::projection","super::projection"))
    (src/"tx_tree.rs").write_text((oracle/"adapter/tree.rs").read_text().split("pub fn render(")[0].replace("crate::projection","super::projection"))
    env["TRANSFORM_DETAILS"]=str(work/"reference-trees.txt")
    for path in [oracle/'typed.rs',oracle/'schema_cases.rs',oracle/'adapter/ty.rs',oracle/'adapter/schema.rs',oracle/'adapter/projection.rs']:
        shutil.copyfile(path,src/path.name)
    ctor=(src/'asserts.rs').read_text().split('let mut l = ',1)[1].split('\n    };',1)[0]
    (src/'lowerer.rs').write_text(ctor+'\n}')
    attrs=(src/'native.rs').read_text().split('#[cfg(test)]')[1].split('fn the_admission')[0]
    names=re.findall(r'for name in \[(.*?)\]',attrs,re.S)
    values=sorted(set(re.findall(r'"[^"]+"',''.join(names)))|{'"data-"','"gesture"','"hatch"','"unknown"','"focus"','"keydown"','"font-optical-sizing"'})
    (src/'attr_inputs.rs').write_text('['+','.join(values)+']')
    candidates = set()
    for name in ('tags','svg','native','style_names'):
        candidates.update(re.findall(r'"([a-zA-Z0-9_-]+)"',(src/(name+'.rs')).read_text()))
    (src/'module_inputs.rs').write_text(json.dumps(sorted(candidates)))
    tests = (src/'native.rs').read_text().split('fn the_admission_is_lowercase_pcen')[1]
    (src/'inputs.rs').write_text('['+','.join(re.findall(r'"[^"]*"',tests))+']')
    env['TRANSFORM_VECTORS'] = str(work/'vectors.tsv')
    for path in ('vectors.tsv','reference-trees.txt'):
        (work/path).unlink(missing_ok=True)
    ref_log=run(cargo+['--lib','vectors::harvest_transforms'],'reference',ref)
    assert 'test vectors::harvest_transforms ... ok' in ref_log
    return (work/'vectors.tsv').read_text()

def lit(x):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(x))+'"'

def replay(raw):
    cases=collections.defaultdict(list)
    for line in raw.splitlines():
        tag,*a=line.split('\t')
        if tag in ('command','admission','attr','chrome') and a[-1]=='-': a[-1]=''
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
        elif tag in ('vertical','loop'):
            test=f'cl_tx_replay_{tag}(data: {lit(a[0])}, expr: {lit(a[1])}, expected: {a[2]})'
        elif tag=='admission':
            labels='decl inferred compiled literal display schema code expected'
            test='cl_tx_replay_admission('+', '.join(k+': '+(x if k in ('schema','code') else lit(x)) for k,x in zip(labels.split(),a))+')'
        elif tag=='bindings':
            labels='data rows attrs required supplied order written error'
            test='cl_tx_replay_bindings('+', '.join(k+': '+(x if k in ('supplied','written') else lit(x)) for k,x in zip(labels.split(),a))+')'
        elif tag=='styles':
            test=f'cl_tx_replay_styles({lit(a[0])})'
        elif tag=='attr':
            test=f'cl_tx_replay_attr(tag: {lit(a[0])}, name: {lit(a[1])}, left: {a[2]}, expected: {lit(a[3])})'
        elif tag=='type':
            test=f'cl_native_typed_fits(decl: {lit(a[0])}, ty: {lit(a[1])})=={a[2]} and cl_native_typed_receives(ty: {lit(a[1])}, decl: {lit(a[0])})=={a[3]}'
        elif tag=='case':
            test=f'cl_native_typed_names_case(decl: {lit(a[0])}, value: {lit(a[1])})=={a[2]}'
        elif tag=='schema':
            test=f'cl_tx_replay_schema(data: {lit(a[0])}, words: {lit(a[1])}, depth: {a[2]}, expected: {lit(a[3])})'
        elif tag in ('event','prop','used','command','split','tags','grouped','template'):
            labels,n={'template':('data rows props mode',3),'grouped':('data rows props mode count',3),'split':('data rows tag props result',5),'tags':('data words expected',3),'command':('data json fields nodes attrs declared call expected',5),'prop':('data rows tag name index yes',4),'event':('data args params name action code expected',4),'used':('data rows tags expected',4)}[tag]
            test='cl_tx_replay_'+tag+'('+', '.join(k+': '+(lit(x) if i<n or k=='expected' else x) for i,(k,x) in enumerate(zip(labels.split(),a)))+')'
        else:
            raise ValueError(line)
        cases[tag].append('  if not ('+test+'): return false\n')
    tests=(oracle/'replay.lsrk').read_text()+'\n'+(oracle/'tree_replay.lsrk').read_text()
    for tag,group in cases.items():
        for i in range(0,len(group),12):
            tests+=f'\npub fn test_cl_transforms_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            tests+=''.join(group[i:i+12])+'  return true\n'
    tests+='\n'+(oracle/'limits.lsrk').read_text()
    return tests,{k:len(v) for k,v in cases.items()}

def check_k(source,raw,replay_only=False):
    tests,counts = replay(raw)
    if replay_only:
        (work/'trial.lsrk').write_text(source+tests)
        print(run([laser,'test','trial.lsrk'],'trial'))
        return
    build = ['build','transforms.lsrk','--release','--lean','--static-lib','libtransforms.a','--emit-abi','abi']
    native = run([laser,*build],'build')
    approved,sites = map(int,re.search(r'LEAN (\d+)/(\d+)',native).groups())
    (work/'suite.lsrk').write_text(source+tests)
    parity = run([laser,'test','suite.lsrk'],'parity')
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',parity).groups())
    assert passed==total and total>0 and '3-arm parity' in parity
    print(counts,parity[-200:],flush=True)
    import faults
    mutants=faults.generate(body(),tests)
    (work/'fault.lsrk').write_text(source+'\n'+tests.split('pub fn test_')[0]+mutants)
    log=run([laser,'test','fault.lsrk'],'fault',fail=True)
    changed,traps=faults.check_results(log)
    killed=changed | set(traps)
    print(len(killed),'independent seeded faults refused, including',len(traps),'overflow mutations',flush=True)
    suite=tests.replace('pub fn test_', '@export_abi\npub fn test_')
    (work/'wasm.lsrk').write_text(source+suite)
    exports=re.findall(r'pub fn (test_cl_\w+)',suite)
    wasm=run([laser,'build','wasm.lsrk','--release','--lean','--target=wasm32',
         *[x for f in exports for x in ('--wasm-export','laser_'+f)]],'wasm')
    run(['node',oracle/'wasm.js',str(total)],'node')
    wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm).groups())
    print('Wasm',total,flush=True)
    rung1=dict(commands=['laser '+' '.join(build),'laser build wasm.lsrk --release --lean --target=wasm32 --wasm-export laser_test_cl_transforms_*'],
                       approved=approved,residual=sites-approved,wasm_approved=wa,wasm_residual=wt-wa)
    rung2=dict(commands=[' '.join(cargo)+' --lib vectors::harvest_transforms','laser test suite.lsrk','laser test fault.lsrk','node oracle/wasm.js '+str(total)],
                       cases=counts,passed=passed,wasm=total,mutations_refused=len(killed),
                       changed_results=len(changed),overflow_mutations={faults.edits[i][0]:n for i,n in traps.items()},
                       functions=[e[0] for e in faults.edits])
    return rung1,rung2

def main():
    base_versions=snapshots()
    def compiler_digest():
        return hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()
    digest=compiler_digest()
    source = joined()
    (work/'transforms.lsrk').write_text(source)
    raw = (oracle/'vectors.tsv').read_text()
    if sys.argv[1:] in (['k'],['replay']):
        check_k(source,raw,sys.argv[1:]==['replay'])
        return
    pins=dict(compiler=env['K_PIN'],exact3=env['EXACT3_PIN'])
    print('pins',pins,flush=True)
    from mirrors import check_tables
    tables=check_tables(tree,root)
    print('Rust tables',tables,flush=True)
    actual=harvest()
    if sys.argv[1:]==['record']:
        print('Rust vectors:', work/'vectors.tsv')
        return
    assert actual==raw, 'Rust answers drifted'
    repo=(root/'../../../../..').resolve()
    gate='unavailable in staged sources without repository metadata'
    if (repo/'.git').exists() and (repo/'scripts/check.mjs').exists():
        gate='npm run check'
        print(run(['npm','run','check'],'repository',repo)[-400:],flush=True)
    print('Repository gate',gate,flush=True)
    rung1,rung2=check_k(source,raw)
    for name in ('run','compare'):
        print(run([sys.executable,'-B',oracle/'adapter'/(name+'.py')],name)[-1600:],flush=True)
    results=json.loads((work/'integration.json').read_text())
    extra=json.loads((work/'extra.json').read_text())
    reached=set(extra['reached'])
    for item in results.values(): reached.update(item['reached'])
    assert {'cl_native_typed_fits','cl_is_module_tag','cl_lower_a11y_merge','cl_lower_chrome','cl_swipe_rows_cells','cl_swipe_rows_warnings','cl_native_bindings','cl_native_check_command'} <= reached
    assert reached==set(json.loads((work/'entries.json').read_text()))
    assert set(extra['bypass']['refused'])==reached
    assert extra['generated']['iterations']>=1_000_000
    assert set(extra['generated']['entries'])<=reached
    assert compiler_digest()==digest, 'Compiler changed during run'
    assert source==joined(), 'Production input changed during run'
    ev=dict(pins=pins,repository_gate=gate,tables=tables,base=base_versions,compiler_sha256=digest,
            rust=run(['rustc','--version'],'rust',tree).strip(),host=platform.platform(),
            types_sha256=hashlib.sha256((work/'types.lsrk').read_bytes()).hexdigest(),
            joined_sha256=hashlib.sha256(source.encode()).hexdigest(),
            vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
            rung1=rung1,rung2=rung2,
            rung3=dict(suites=results,supplementary=extra))
    print('Evidence:',work/'evidence.json')
    (work/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')

if __name__=='__main__':
    main()
