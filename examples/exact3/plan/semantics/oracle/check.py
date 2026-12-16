"""Rebuild the K library, independent Rust answers and the scratch adapter."""
import csv, gzip, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

src = Path.cwd()
env = os.environ
laser = env['LASER']
rust = Path(env['RUST_TREE']).resolve() if 'RUST_TREE' in env else None
target = Path(env['CARGO_TARGET_DIR'])
work = Path(tempfile.mkdtemp(prefix='semantics.', dir=env['TMPDIR']))
print(work, flush=True)
result = dict(exact3_pin=env.get('EXACT3_PIN', 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
              compiler_pin=env.get('K_PIN') or env['LASER_PIN'],
              compiler_sha256=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest(),
              host=platform.platform(), rungs={'1':[], '2':[], '3':[]}, ok=False)

def clean(s):
    for path,token in [(work,'$WORK'),(src,'$SRC'),(src.parent,'$PLAN'),(rust,'$RUST_TREE'),
                       (target,'$CARGO_TARGET_DIR'),(laser,'$LASER')]:
        if path is not None: s=s.replace(str(path),token)
    return s

def run(rung,*args,cwd=work,reject=False):
    command=clean(shlex.join(list(map(str,args))))
    print(command[:140],flush=True)
    row=dict(command=command,cwd=clean(str(cwd)))
    result['rungs'][str(rung)].append(row)
    proc=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    row['exit']=proc.returncode
    output=proc.stdout
    if bool(proc.returncode)!=reject or (reject and ('FAIL' not in output or 'invalidated' in output)):
        row['failure']=clean(output[-3000:])
        raise RuntimeError(row['failure'])
    if '--json' in args:
        data=json.loads(output)
        if 'arms' in data:
            assert set(data['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            assert data['ok'] and data['passed'] and not data['failed']
            assert data['test_report_version']==2 and not data['entry_errors'] and not data['fuel_exhausted']
            entry,=data['entries']
            assert Path(entry['path']).name==args[2] and entry['status']=='complete'
            assert not entry['error'] and not entry['imported_tests']
            assert len(entry['tests'])==data['passed'] and all(t['status']=='passed' for t in entry['tests'])
            row.update(report_version=2,entry=entry['status'])
            row.update(arms=data['arms'],passed=data['passed'])
        else:
            assert data['verification_mode']=='lean4' and data['lean_certify_ok']
            row.update(approved=data['lean_approved_sites'],residual=len(data['lean_residuals']))
    if reject:
        row['refused']=next(l.strip() for l in output.splitlines() if 'FAIL' in l)
    return output

def join(*names):
    return '\n'.join((src/(n+'.lsrk')).read_text() for n in names)+'\n'

def build(name,code,wasm=False):
    path=name+'.lsrk'
    (work/path).write_text(code)
    run(1,laser,'verify',path,'--lean','--json')
    run(1,laser,'build',path,'--release','--lean','--emit-abi',name+'abi','--static-lib','lib'+name+'.a')
    if wasm:
        run(1,laser,'build',path,'--release','--lean','--target=wasm32','-o',name+'.wasm')

def replay(name,code,tests,edits):
    assert gzip.decompress((src/'oracle'/(name+'.txt.gz')).read_bytes())==tests.encode(),name
    groups={'validation':['base','topology','validate'],'edits':['design','lookups']}
    for group in [name]+groups.get(name,[]):
        extra = src/'oracle'/('guard_'+group+'.lsrk')
        if extra.exists():
            tests+=extra.read_text()
    path=name+'test.lsrk'
    (work/path).write_text(code+tests)
    run(2,laser,'test',path,'--json')
    for i,(old,new) in enumerate(edits):
        assert old in code
        path=name+'mut'+str(i)+'.lsrk'
        (work/path).write_text(code.replace(old,new,1)+tests)
        run(2,laser,'test',path,reject=True)
        result['rungs']['2'][-1]['edit']=[old,new]

def build_rust():
    global libraries, exact_plan
    log=run(2,'cargo','build','--offline','--locked','--release','-p','exact-plan','--message-format=json',cwd=rust)
    messages=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    artifacts=[(m['target']['name'],Path(f)) for m in messages if m.get('reason')=='compiler-artifact'
               for f in m['filenames'] if f.endswith('.rlib')]
    libraries=[p for _,p in artifacts]
    exact_plan,=[p for name,p in artifacts if name=='exact_plan']
    assert all(p.is_file() for p in libraries)
    result['rlibs']=len(libraries)
    run(2,'rustc','--edition=2021','-O',src.parent/'oracle/debug_table.rs','-o','debugtable')
    debug=run(2,'./debugtable')
    assert debug.strip()==(src.parent/'debug.lsrk').read_text().strip()
    result['unicode_scalars']=0x110000-0x800

def compile_rust(name,*flags):
    deps=sorted({p.parent for p in libraries})
    run(2,'rustc','--edition=2021','-Copt-level=3','-Ccodegen-units=1','-Cpanic=abort',work/(name+'.rs'),
        '--extern','exact_plan='+str(exact_plan),
        *['-Ldependency='+str(d) for d in deps],*flags,'-o',work/name,cwd=rust)

def prepare_tables():
    from adapter.project import projection,layouts
    tables=json.loads((rust/'plan/tables/format.json').read_text())['tables']
    names=set('component_defs component_uses component_def_frames component_use_frames component_use_actions component_slots derives slots regions arms nodes sources modules fetch_parts fetches module_events views tools hatches route_guards types fields faces families stacks stack_members resources mutations args timers surface_args surfaces activity_slots looks routes texts locales list_maxima route_inspectors resource_pages'.split())
    assert [(t['name'], f['name']) for t in tables for f in t['fields'] if f['codec']=='bytes'] == [
        ('resources','initial'), ('resources','initial_args'), ('resources','placeholder_value'), ('routes','pages_args')]
    fields=[(i,t['name'],j,f['name']) for i,t in enumerate(tables) for j,f in enumerate(t['fields'])]
    (work/'fields.rs').write_text('match (table,field){'+''.join(f'("{t}","{f}")=>({i},{j}),' for i,t,j,f in fields)+'_=>panic!()}')
    field='fn sem_field(table:&str,field:u8)->&\'static str{match (table,field){'+''.join(f'("{t}",{j})=>"{f}",' for i,t,j,f in fields)+'_=>panic!()}}'
    (work/'projection.rs').write_text(projection(tables,names)+field+'\n')
    layout = layouts(tables,names)
    assert layout == (src/'oracle/layouts.lsrk').read_text()
    return layout

def component_tests(code):
    query=(rust/'plan/tests/query.rs').read_text().split('fn component_slot_cycles')[1].split('#[test]')[0]
    query=query[query.index('{'):query.rindex('}')]
    query=re.sub(r'        assert(?:_eq)?!\([\s\S]*?\n        \)+;','        validate(&plan);',query)
    assert 'validate(&plan)' in query
    (work/'query.rs').write_text(query+(src/'oracle/more.rs').read_text()+'}')
    shutil.copy(src/'oracle/components.rs',work)
    compile_rust('components')
    lines=run(2,'./components').splitlines()
    lines += [re.sub(r'op: (\d),',r'op: 1\1,',s) for s in lines]
    vectors=''.join(f'pub fn test_plan_components_{i}() -> bool:\n\treturn {s}\n' for i,s in enumerate(lines))
    assert gzip.decompress((src/'oracle/components.txt.gz').read_bytes()) == vectors.encode()
    result['components']=len(lines)
    result['private_component_checks']=sum('op: 6,' in s or 'op: 16,' in s for s in lines)
    result['component_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('components',code,vectors,[('walk: uses+i','walk: i'),('top>=16','top>=15'),('u.args.len!=d.props.len','u.args.len<d.props.len'),('entry.visited==walk','entry.visited!=walk'),('action>=r.start','action>r.start'),('derive>=r.start','derive>r.start'),
        ('if child.best>=16:', 'if child.best>16:'),
        ('if slot.owner!=d.arm:', 'if slot.owner==d.arm:'),
        ('if not p.unsettled or p.owner!=d.arm:', 'if not p.unsettled:'),
        ('if f.action_args.len!=expected:', 'if f.action_args.len==expected:'),
        ('if found!=a.region:', 'if found==a.region:'),
        ('if r.parent!=PLAN_NONE or r.arm!=PLAN_NONE:', 'if r.arm!=PLAN_NONE:'),
        ('or not framed: return plan_semantics_bad', 'or framed: return plan_semantics_bad'),
        ('if f.def==def:', 'if f.def!=def:'),('if f.use_id==use_id:', 'if f.use_id!=use_id:'),
        ('if a.region==region: return true','if a.region!=region: return true'),
        ('let limit=PLAN_MAX_SITE_DEPTH+1','let limit=PLAN_MAX_SITE_DEPTH'),
        ('let limit=PLAN_MAX_SITE_DEPTH+1','let limit=PLAN_MAX_SITE_DEPTH+2'),
        ('edges[last].following=next','edges[last].following=PLAN_NONE'),
        ('if child.color==1:', 'if child.color==3:'),
        ('row: i, field: 2)\n\t\tlet rid=a.region','row: i, field: 1)\n\t\tlet rid=a.region'),
        ('not p.unsettled or p.owner!=d.arm','p.owner!=d.arm')])
    shutil.copy(src/'oracle/chain.rs',work)
    compile_rust('chain','-L'+str(work),'-lstatic=sem')
    run(2,'./chain')
    result['native_chain']=int((work/'chain.count').read_text())

def integrated():
    from adapter.overlay import prepare
    tree=prepare(work,rust)
    assert all((tree/p.relative_to(rust)).read_bytes()==p.read_bytes() for p in (rust/'plan/tests').rglob('*.rs'))
    reference={}
    for path in [rust,tree]:
        for crate in ['exact-plan','exact-plan-analysis']:
            log=run(3,'cargo','test','--offline','--locked','-p',crate,cwd=path)
            counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
            passed,ignored=[sum(map(int,col)) for col in zip(*counts)]
            assert passed>0
            if path==rust:
                reference[crate]=counts
            else:
                assert counts==reference[crate],(crate,counts,reference[crate])
            result['rungs']['3'][-1].update(passed=passed,ignored=ignored)

    (work/'probes.rs').write_text((src/'oracle/adapter/probes.rs').read_text() + (src/'oracle/errors.rs').read_text() + (work/'sample.rs').read_text())
    compile_rust('probes')
    expected=run(2,'./probes')
    (tree/'plan/examples').mkdir(exist_ok=True)
    shutil.copy(work/'probes.rs',tree/'plan/examples')
    actual=run(3,'cargo','run','--offline','--locked','--quiet','-p','exact-plan','--example','probes',cwd=tree)
    assert actual.endswith(expected)
    stock=work/'stock'
    shutil.copytree(rust,stock,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    answers_by_driver={}
    for path in (stock,tree):
        (path/'plan/examples').mkdir(exist_ok=True)
        for driver in ('refusals','ids'):
            shutil.copy(src/'oracle/adapter'/(driver+'.rs'),path/'plan/examples')
            answers=run(3,'cargo','run','--offline','--locked','--quiet','-p','exact-plan','--example',driver,cwd=path)
            if path==stock:
                answers_by_driver[driver]=answers[answers.index('refused\n' if driver=='refusals' else 'owner 0 '):]
            else:
                assert answers.endswith(answers_by_driver[driver])
    result['panic_cases']=answers_by_driver['refusals'].splitlines().count('refused')
    assert result['panic_cases']>0
    result['id_cases']=answers_by_driver['ids'].splitlines()
    # Rebuild the same drivers against the adapter and compare their
    # entire outputs with the release reference. Only scratch examples change.
    result['runtime_replays']={}
    for name in ('sources','validate','edits','paths'):
        example='replay_'+name
        folder=tree/'plan/examples'/example
        folder.mkdir()
        shutil.copy(work/(name+'.rs'),folder/'main.rs')
        for part in ('fixtures','projection','fields','labels','sample','waits','settled','settled_case','pages','ranges'):
            shutil.copy(work/(part+'.rs'),folder)
        answers=run(3,'cargo','run','--offline','--locked','--quiet','-p','exact-plan','--example',example,cwd=tree)
        stock_output=run(2,'./'+name)
        assert answers.endswith(stock_output),name
        result['runtime_replays'][name]=hashlib.sha256(stock_output.encode()).hexdigest()
    import bypass
    result['method_replacements'],result['bypass_rejected']=bypass.check(tree,work,run)
    result['extra_output_lines']=len(expected.splitlines())
    result['extra_sha256']=hashlib.sha256(expected.encode()).hexdigest()

def diagnostic_tests(code):
    for name in ('diagnostics.rs', 'errors.rs', 'adapter/labels.rs'):
        shutil.copy(src/'oracle'/name,work)
    compile_rust('diagnostics')
    vectors=run(2,'./diagnostics')
    result['diagnostics']=vectors.count('pub fn test_plan_')
    result['diagnostics_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('diagnostics',code,vectors,[('Truncated { needed: 2','Truncated { needed: 3'),
        ('BadJump { pc: 6, target: 7','BadJump { pc: 6, target: 6'),
        ('if n>output.len: return n','if n>=output.len: return n')])

def edit_tests(code):
    shutil.copy(src/'oracle/adapter/ranges.rs',work)
    shutil.copy(src/'oracle/edits.rs',work)
    compile_rust('edits')
    cases=run(2,'./edits').split('---\n')[1:]
    vectors=''.join(f'pub fn test_plan_edits_{i}() -> bool:\n{s}' for i,s in enumerate(cases))
    result['edits']=len(cases)
    result['edits_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('edits',code,vectors+join('oracle/state'),[
        ('b"terminal"','b"terminaL"'),
        ('slot=(i%n)*3+i/n','slot=i'),
        ('if borrow: return 1','if borrow: return 0'),
        ('sources[i%n]>=2','sources[i%n]>2'),
        ('if seen.at(j)==range:', 'if seen.at(j)!=range:'),
        ('else if previous!=PLAN_NONE: id=previous','else if previous!=PLAN_NONE: id=0')])

def validation_tests(code):
    text=(rust/'plan/tests/format.rs').read_text()
    sample=text[text.index('fn sample()'):].split('#[test]')[0]
    (work/'sample.rs').write_text(sample)
    waits=text.split('for (wait, maximum, frame, tolerance) in ')[1].split('] {')[0]+']'
    (work/'waits.rs').write_text(waits)
    query=(rust/'plan/tests/query.rs').read_text().split('fn component_slot_cycles')[1]
    helpers=query[query.index('{'):query.index('// Case 1:')]
    (work/'settled_case.rs').write_text(helpers+'let (p,_,_,_,_)=include!("settled.rs"); vector(&p);}')
    shutil.copy(src/'oracle/settled.rs',work)
    pages=text.split('fn paginated_resources_negotiate_and_validate_before_loading() {')[1]
    setup=pages.split('    let plain =')[0]+'    builder.resource_pages'+pages.split('    builder.resource_pages')[1].split('    let bytes =')[0]
    faults=pages[pages.index('    refuse(|bad|'):pages.index('    let mut orphan')]
    faults+='''refuse(|bad| bad.resources[0].placeholder_value.len=1);
        refuse(|bad| bad.types[0].kind=TypeKind::Bool);
        refuse(|bad| bad.resources[0].each=ArgsRange{start:0,len:2});
        refuse(|bad| bad.resource_pages[0].query_key_expr.offset=0);
        refuse(|bad| {bad.resources[0].source=StrId(u32::try_from(bad.strings.len()).unwrap()); bad.strings.push("exactPage");});
        refuse(|bad| {bad.list_maxima.clear();bad.resource_pages[0].max_pages=0;});'''
    (work/'pages.rs').write_text('{'+setup+'pagination_cases(&plan.resource_pages[0]); vector(&plan); let refuse=|f:fn(&mut Plan)|{let mut bad=plan.clone();f(&mut bad);if bad.resource_pages[0].next_expr.len==u32::MAX {assert!(Plan::decode(&bad.encode()).is_err());} else {vector(&bad);}};'+faults+'}')
    shutil.copy(src/'oracle/adapter/labels.rs',work)
    shutil.copy(src/'oracle/validate.rs',work)
    compile_rust('validate')
    cases=run(2,'./validate').split('---\n')[1:]
    vectors=''.join(f'pub fn test_plan_validation_{i}() -> bool:\n{s}' for i,s in enumerate(cases))
    result['validation']=len(cases)
    result['validation_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('validation',code,vectors,[
        ('if site>=first:', 'if site>first:'),
        ('stack.members.len>64','stack.members.len>=64'),
        (' and f.stretch_max==g.stretch_max',''),
        ('stacks>65536','stacks>65537'),
        ('t.max_ms!=0 and t.wait<3','t.max_ms!=0 and t.wait<=3'),
        ('t.wait>4','t.wait>5'),('color==1: return plan_semantics_issue','color==3: return plan_semantics_issue'),('if below==PLAN_NONE:', 'if below!=PLAN_NONE:')])

def source_tests(code):
    shutil.copy(src/'oracle/sources.rs',work)
    compile_rust('sources')
    words=run(2,'./sources').split('let w=')[1:]
    vectors=''.join(f'pub fn test_plan_words_{i}() -> bool:\n\tlet w={s}' for i,s in enumerate(words))
    result['words']=len(words)
    result['words_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('words',code,vectors,[('for j in 0..<6:','for j in 0..<5:'),('revert-layer','revert_layer'),('exactAccount','exactAccounts'),('exactMIDI','exactMidi'),('1<<i','2<<i'),('state subject error','state wrong error')])

def full():
    lead=join('../types','../entry','../vendor/base/text','../reader','../writer','../debug','../pool')
    rows=join('../schema/wire','../schema/rows','../generated/constants','../generated/typed')

    deps='code/patch code/layout code/bytecode code/decode code/asm code/unsettled code/page values/page values/slots values/scalar values/shared values/text values/value texts/hour texts/requests texts/common texts/strings texts/locales'
    code=lead+rows+join('paths','sources','components','topology')+join(*['../'+n for n in deps.split()])+join('base','validate','lookups','edits','design','diagnostics','publication')
    if sys.argv[1:]!=['build']:
        code+=prepare_tables()+join('oracle/adapter/components','oracle/adapter/validation','oracle/adapter/edits','oracle/adapter/diagnostics')
    code=re.sub(r'(?m)^from .*\n','',code)
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',code)
    assert len(names)==len(set(names))
    missing=set(re.findall(r'\b((?:base|plan)_\w+)\(',code)).difference(names)
    assert not missing,missing
    from link import codec
    from shared_join import imported
    linked=codec(code,sys.argv[1:]!=['build'])
    build('sem',linked)
    graph=linked
    if sys.argv[1:]==['build']:
        graph+=join('oracle/layouts','oracle/adapter/components')
    (work/'direct.lsrk').write_text(imported(src.parent,work,graph))
    log=run(1,laser,'build','direct.lsrk','--release','--lean','--emit-abi','directabi','--static-lib','libdirect.a')
    approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    result['shared_modules']=dict(approved=approved,residual=total-approved)
    run(1,'python3',src.parent/'oracle/records.py',work/'sem.lsrk')
    run(1,laser,'build','imported.lsrk','--release','--lean','--static-lib','libimported.a')
    if sys.argv[1:]==['build']: return
    import plan_checks
    (work/'plan_opstest.lsrk').write_text(plan_checks.test_source(work))
    run(2,laser,'test','plan_opstest.lsrk','--json')
    (work/'projectiontest.lsrk').write_text(code+join('oracle/guard_projection'))
    run(2,laser,'test','projectiontest.lsrk','--json')
    result['shared_plan_mutation']=plan_checks.verify_sweep(work,result['compiler_pin'])
    result['shared_plan_skips']=plan_checks.bypass(work/'skips',laser)
    (work/'publicationtest.lsrk').write_text(join('../types','../vendor/base/text','../reader','../writer','publication','oracle/guard_publication'))
    run(2,laser,'test','publicationtest.lsrk','--json')
    narrow=lead+rows+join('paths','components')+prepare_tables()+join('oracle/adapter/components')
    diagnostic_tests(lead+join('paths','sources','diagnostics','oracle/adapter/diagnostics'))
    from link import dependencies
    shutil.copy(src/'oracle/redecode.rs',work)
    compile_rust('redecode')
    vectors=run(2,'./redecode')
    result['redecode']=vectors.count('pub fn test_plan_')
    result['redecode_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('redecode', dependencies()+join('redecode'), vectors, [
        ('if plan_semantics_terminal(surface):', 'if false:'),
        ('if plan_semantics_terminal(surface):', 'if true:')])
    edit_tests(code)
    validation_tests(code)
    component_tests(narrow)
    shutil.copy(src/'oracle/generated.rs',work)
    compile_rust('generated','-L'+str(work),'-lstatic=sem')
    stream=json.loads(run(2,'./generated'))
    assert all(n>=1_000_000 for n in stream['cases'])
    stream['order']=['asset_path','css_family','guard_resources','static_pages']
    assert len(stream['order'])==len(stream['cases'])
    result['generated']=stream
    integrated()

def mutation_receipt(records):
    def key(r):
        return tuple(r[k] for k in ('file','line','was','became'))
    with (src/'mutation-survivors.tsv').open() as file:
        explanations=list(csv.DictReader(file,delimiter='\t'))
    survivors=[]
    receipts={}
    implementations=(src/'order').read_text().split()
    assert set(implementations)=={p.name for p in src.glob('*.lsrk')}
    for name in implementations:
        source=(src/name).read_text().splitlines()
        path=(work/'mutations'/name).with_suffix('.tsv')
        with path.open() as file:
            rows=list(csv.DictReader(file,delimiter='\t'))
        assert rows
        for r in rows:
            assert r['file']=='semantics/'+name and r['source']==source[int(r['line'])-1].strip()
            assert r['result'] in ('refused','SURVIVED')
            if r['result']=='SURVIVED':
                survivors.append(key(r))
        receipts[name]=dict(**records[name],sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
            sampled=len(rows), refused=sum(r['result']=='refused' for r in rows))
    assert sorted(survivors)==sorted(key(r) for r in explanations if r['reason'])
    result['kmutate_receipt']=dict(files=receipts, sampled=sum(r['sampled'] for r in receipts.values()),
        refused=sum(r['refused'] for r in receipts.values()), equivalent=len(explanations))

def main():
    from wasm_shared import snapshots, finish
    result['base_text_sha256']=snapshots()['vendor/base/text.lsrk']['sha256']
    narrow=join('../types','../vendor/base/text','paths','sources')
    build('narrow',narrow,True)
    if sys.argv[1:]==['build']: return full()
    result['rustc']=run(2,'rustc','--version').strip()
    assert result['rustc'].startswith('rustc 1.100.1 ')
    build_rust()
    tests=(rust/'plan/tests/format.rs').read_text().split('fn font_sources_are_portable_local_relative_paths()')[1].split('///')[0]
    cases=re.findall(r'build\((".*?")\)',tests)+re.findall(r'^        (".*"),$',tests,re.M)
    assert cases
    (work/'fixtures.rs').write_text('['+','.join(cases)+']')
    if sys.argv[1:]==["bench"]:
        shutil.copy(src/"oracle/bench.rs",work)
        compile_rust("bench","-L"+str(work),"-lstatic=narrow")
        print(run(2,"./bench"),end="")
        return
    shutil.copy(src/'oracle/paths.rs',work)
    compile_rust('paths')
    vectors=run(2,'./paths')
    result['paths']=vectors.count('pub fn')
    result['paths_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('paths',narrow,vectors,[('b<32','b<31'),('b==37','b==1'),('source.len!=2','source.len!=1')])
    source_tests(narrow)
    run(1,laser,'build',src/'repro/arena.lsrk','--release','--lean','--target=wasm32','-o','arena.wasm')
    checks=int(run(2,'node',src/'oracle/wasm.js'))
    assert checks==result['paths']+result['words']*6
    result['wasm']=checks
    result['wasm_arena']=2
    full()
    finish(work,result)
    mutation_receipt(campaign.result())
    assert result['compiler_sha256']==hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()
    with (src/'coverage.csv').open() as file:
        coverage=list(csv.DictReader(file))
    result['files']={row['rust_path']:int(row['rung']) for row in coverage}
    assert len(coverage)==len(result['files']) and result['files']=={'plan/src/components.rs':3,'plan/src/lib.rs':3}
    for row in coverage:
        assert int(row['rust_lines'])==(rust/row['rust_path']).read_bytes().count(b'\n')
    result['coverage']=coverage
    result['mutations_rejected']=sum('edit' in x for x in result['rungs']['2'])
    result['ok']=True

from concurrent.futures import ThreadPoolExecutor
from receipts import seed
try:
    with ThreadPoolExecutor(max_workers=1) as executor:
        if not sys.argv[1:]:
            campaign=executor.submit(seed,work,run,result['compiler_pin'])
        main()
finally:
    if not sys.argv[1:]:
        report=json.dumps(result,indent=2)+'\n'
        (work/'evidence.json').write_text(report)
        print(work/'evidence.json', flush=True)
