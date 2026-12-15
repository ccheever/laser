"""Rebuild the K library, independent Rust answers and the scratch adapter."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

src = Path.cwd()
env = os.environ
laser = env['LASER']
rust = Path(env['RUST_TREE'])
target = Path(env['CARGO_TARGET_DIR'])
work = Path(tempfile.mkdtemp(prefix='semantics.', dir=env['TMPDIR']))
print(work, flush=True)
if shutil.which('llvm-ar'):
    (work/'ar').symlink_to(shutil.which('llvm-ar'))
    env['PATH'] = str(work)+':'+env['PATH']
result = dict(exact3_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
              compiler_pin='dc92ac9bdf9c69cb80b57c2959c232341494323a',
              host=platform.platform(), rungs={'1':[], '2':[], '3':[]}, ok=False)

def clean(s):
    for path,token in [(work,'$WORK'),(src,'$SRC'),(src.parent,'$PLAN'),(rust,'$RUST_TREE'),
                       (target,'$CARGO_TARGET_DIR'),(laser,'$LASER')]:
        s=s.replace(str(path),token)
    return s

def run(rung,*args,cwd=work,reject=False):
    command=clean(shlex.join(list(map(str,args))))
    print(command[:140],flush=True)
    row=dict(command=command,cwd=clean(str(cwd)))
    result['rungs'][str(rung)].append(row)
    proc=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    row['exit']=proc.returncode
    output=proc.stdout
    if bool(proc.returncode)!=reject or (reject and 'FAIL' not in output):
        row['failure']=clean(output[-3000:])
        raise RuntimeError(row['failure'])
    if '--json' in args:
        data=json.loads(output)
        if 'arms' in data:
            assert set(data['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            assert data['passed'] and not data['failed']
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
    path=name+'test.lsrk'
    (work/path).write_text(code+tests)
    run(2,laser,'test',path,'--json')
    for i,(old,new) in enumerate(edits):
        assert old in code
        path=name+'mut'+str(i)+'.lsrk'
        (work/path).write_text(code.replace(old,new,1)+tests)
        run(2,laser,'test',path,reject=True)
        result['rungs']['2'][-1]['edit']=[old,new]

def compile_rust(name,*flags):
    release=target/'release'
    deps=sorted(set(p.parent for p in release.rglob('*.rlib')))
    run(2,'rustc','--edition=2021','-Copt-level=3','-Clto=thin','-Ccodegen-units=1','-Cpanic=abort',work/(name+'.rs'),
        '--extern','exact_plan='+str(release/'libexact_plan.rlib'),
        *['-Ldependency='+str(d) for d in deps],*flags,'-o',work/name,cwd=rust)

def prepare_tables():
    from adapter.project import projection,layouts
    tables=json.loads((rust/'plan/tables/format.json').read_text())['tables']
    names=set('component_defs component_uses component_def_frames component_use_frames component_use_actions component_slots derives slots regions arms nodes types fields faces families stacks stack_members resources mutations args timers surface_args surfaces activity_slots looks routes texts locales list_maxima route_inspectors resource_pages'.split())
    fields=[(i,t['name'],j,f['name']) for i,t in enumerate(tables) for j,f in enumerate(t['fields'])]
    (work/'fields.rs').write_text('match (table,field){'+''.join(f'("{t}","{f}")=>({i},{j}),' for i,t,j,f in fields)+'_=>panic!()}')
    field='fn sem_field(table:&str,field:u8)->&\'static str{match (table,field){'+''.join(f'("{t}",{j})=>"{f}",' for i,t,j,f in fields)+'_=>panic!()}}'
    (work/'projection.rs').write_text(projection(tables,names)+field+'\n')
    return layouts(tables,names)

def component_tests(code):
    query=(rust/'plan/tests/query.rs').read_text().split('fn component_slot_cycles')[1].split('#[test]')[0]
    query=query[query.index('{'):query.rindex('}')]
    query=re.sub(r'        assert(?:_eq)?!\([\s\S]*?\n        \)+;','        validate(&plan);',query)
    assert query.count('validate(&plan)')==3
    (work/'query.rs').write_text(query+(src/'oracle/more.rs').read_text()+'}')
    shutil.copy(src/'oracle/components.rs',work)
    compile_rust('components')
    lines=run(2,'./components').splitlines()
    vectors=''.join(f'pub fn test_plan_components_{i}() -> bool:\n\treturn {s}\n' for i,s in enumerate(lines))
    result['components']=len(lines)
    result['component_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('components',code,vectors,[('top>=16','top>=15'),('u.args.len!=d.props.len','u.args.len<d.props.len'),('entry.visited==walk','entry.visited!=walk'),('action>=r.start','action>r.start'),('derive>=r.start','derive>r.start')])
    shutil.copy(src/'oracle/chain.rs',work)
    compile_rust('chain','-L'+str(work),'-lstatic=sem')
    run(2,'./chain')
    result['native_chain']=20000

def integrated():
    from adapter.overlay import prepare
    tree=prepare(work,rust)
    for path in [rust,tree]:
        for crate in ['exact-plan','exact-plan-analysis']:
            log=run(3,'cargo','test','--offline','--locked','-p',crate,cwd=path)
            counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
            passed,ignored=[sum(map(int,col)) for col in zip(*counts)]
            assert (passed,ignored)==((164,3) if crate=='exact-plan' else (28,0))
            result['rungs']['3'][-1].update(passed=passed,ignored=ignored)

def validation_tests(code):
    text=(rust/'plan/tests/format.rs').read_text()
    sample=text[text.index('fn sample()'):].split('#[test]')[0]
    (work/'sample.rs').write_text(sample)
    waits=text.split('for (wait, maximum, frame, tolerance) in ')[1].split('] {')[0]+']'
    (work/'waits.rs').write_text(waits)
    shutil.copy(src/'oracle/validate.rs',work)
    compile_rust('validate')
    cases=run(2,'./validate').split('---\n')[1:]
    vectors=''.join(f'pub fn test_plan_validation_{i}() -> bool:\n{s}' for i,s in enumerate(cases))
    result['validation']=len(cases)
    result['validation_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('validation',code,vectors,[('t.wait>4','t.wait>5'),('color==1: return plan_semantics_issue','color==3: return plan_semantics_issue'),('if below==PLAN_NONE:', 'if below!=PLAN_NONE:')])

def source_tests(code):
    shutil.copy(src/'oracle/sources.rs',work)
    compile_rust('sources')
    words=run(2,'./sources').split('let w=')[1:]
    vectors=''.join(f'pub fn test_plan_words_{i}() -> bool:\n\tlet w={s}' for i,s in enumerate(words))
    result['words']=len(words)
    result['words_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('words',code,vectors,[('revert-layer','revert_layer'),('exactAccount','exactAccounts'),('exactMIDI','exactMidi'),('1<<i','2<<i'),('state subject error','state wrong error')])

def full():
    lead=join('../types','../entry','../vendor/base/text','../reader','../writer','../debug','../pool')
    rows=join('../schema/rows','oracle/typed')
    narrow=lead+rows+join('paths','components')+prepare_tables()+join('oracle/adapter/components')
    deps='code/patch code/layout code/bytecode code/decode code/asm code/unsettled code/page values/slots values/scalar values/shared values/text values/value texts/hour texts/common texts/strings texts/locales'
    code=lead+rows+join('paths','sources','components','topology')+join(*['../'+n for n in deps.split()])+join('base','validate')+prepare_tables()+join('oracle/adapter/components','oracle/adapter/validation')
    code=re.sub(r'(?m)^from .*\n','',code)
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',code)
    assert len(names)==len(set(names))
    missing=set(re.findall(r'\b((?:base|plan)_\w+)\(',code)).difference(names)
    assert not missing,missing
    build('sem',code)
    run(1,'python3',src.parent/'oracle/records.py',work/'sem.lsrk')
    run(1,laser,'build','imported.lsrk','--release','--lean','--static-lib','libimported.a')
    validation_tests(code)
    component_tests(narrow)
    integrated()

def main():
    narrow=join('../types','../vendor/base/text','paths','sources')
    build('narrow',narrow,True)
    if sys.argv[1:]==['build']: return
    run(2,'cargo','build','--offline','--locked','--release','-p','exact-plan',cwd=rust)
    tests=(rust/'plan/tests/format.rs').read_text().split('fn font_sources_are_portable_local_relative_paths()')[1].split('///')[0]
    cases=re.findall(r'build\((".*?")\)',tests)+re.findall(r'^        (".*"),$',tests,re.M)
    assert len(cases)==14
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
    replay('paths',narrow,vectors,[('b==37','b==1'),('source.len!=2','source.len!=1')])
    source_tests(narrow)
    full()
    result['ok']=True

try:
    main()
finally:
    if not sys.argv[1:]:
        (src/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
