from pathlib import Path
import json, os, platform, re, shlex, shutil, subprocess, sys

root=Path.cwd()
rust=Path(os.environ['RUST_TREE']).resolve()
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'assertions'
work.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(work)
laser=os.environ['LASER']
from join import modules, join
bench=sys.argv[1:]==['bench']
def pin(name,key):
    if 'KPORT' in os.environ:
        return subprocess.check_output(['cat',Path(os.environ['KPORT'])/name],text=True).strip()
    return os.environ[key]

report=dict(host=platform.platform(),compiler_pin=pin('compiler-pin','LASER_PIN'),
            exact3_pin=pin('exact3-pin','EXACT3_PIN'),rungs={'1':[],'2':[],'3':[]},failed_steps=[])
def clean(s):
    for path,short in [(work,'$WORK'),(root,'$GROUP'),(rust,'$RUST_TREE'),(laser,'$LASER'),(target,'$CARGO_TARGET_DIR')]:
        s=s.replace(str(path),short)
    return s

def run(level,name,args,cwd=work,mutant=False,env=None):
    entry=dict(name=name,command=clean(shlex.join(map(str,args))),cwd=clean(str(cwd)))
    report['rungs'][str(level)].append(entry)
    print(name,flush=True)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env=env)
    (work/(name+'.log')).write_bytes(p.stdout)
    s=p.stdout.decode(errors='replace')
    entry['exit']=p.returncode
    if m:=re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',s):
        entry.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if m:=re.search(r'(\d+)/(\d+) passed \(Native',s):
        entry.update(passed=int(m[1]),total=int(m[2]))
    ok=p.returncode==0
    if mutant:
        ok=not ok and 'FAIL test_cli_' in s
        entry['refused']=ok
    if not ok:
        entry['output']=clean(s[-1600:])
        report['failed_steps'].append(name)
        print(entry['output'])
    return s

def prepare():
    report['rustc_version']=run(2,'rustc',['rustc','--version']).strip()
    assert report['rustc_version'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    run(1,'vendor',['python3','../../../base/refresh.py','vendor/base'],root)
    for p in (root/'vendor/base').glob('*.lsrk'):
        shutil.copyfile(p,work/p.name)
    for p in ('replay.py','pages_test.lsrk','values_test.lsrk','scenario_test.lsrk','preview_test.lsrk','why_test.lsrk','harvest_scenarios.rs','harvest_preview.rs','harvest_why.rs','adapter/edges.rs','adapter/preview_input.rs','wasm.js','harvest.rs','harvest_pages.rs','harvest_values.rs','adapter/value.rs'):
        shutil.copyfile(root/'oracle'/p,work/Path(p).name)
    for name in modules:
        (work/name).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(root/name,work/name)
    source=join(work)
    (work/'assertions.lsrk').write_text(source)
    run(1,'verify',[laser,'verify','assertions.lsrk','--lean'])
    run(1,'build',[laser,'build','assertions.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libassertions.a'])
    return source

def harvest():
    cli=rust/'contract/cli'
    page=(cli/'src/route_pages.rs').read_text()
    original='use contract_syntax::{File,RouteParamKindAst};\n'
    original+=page[page.index('pub(crate) const'):page.index('/// Evaluate and validate')]
    original+=page[page.index('fn validate_segment'):page.index('fn pages_err')]
    vn=(cli/'src/vnext.rs').read_text()
    scenario=(cli/'src/assert_scenarios.rs').read_text()
    original+=vn[vn.index('pub(crate) fn format_value'):vn.index('fn eval_code')]
    original+=scenario[scenario.index('fn value_is_finite'):scenario.index('fn check_state_invariants')]
    original+="""
use exact_plan::{Plan,SlotsId};
use exact_core_eval::{lower,run,Scope,Step,Trap};
use std::rc::Rc;
use contract_syntax::{Expr,Component,Span};
use contract::CompileError;
"""
    original+=vn[vn.index('pub(crate) fn assert_err'):vn.index('/// Evaluate all top-level')]
    original+=vn[vn.index('fn collect_action_footprint('):]
    original+=scenario[scenario.index('const MAX_ASSERT'):scenario.index('/// Evaluate every')]
    original+=scenario[scenario.index('fn check_expr_purity'):scenario.index('fn stmts_use_route')]
    original+=scenario[scenario.index('fn find_lifted_action'):scenario.index('fn snapshot_slots')]
    fixture=scenario[scenario.index('let mut plan = Plan::default()'):scenario.index('let mut sc = PureScenario::boot(plan)')]
    (work/'snapshot.rs').write_text('fn fixture() -> Plan {\n'+fixture+'plan\n}\n')
    suite=(cli/'tests/vnext/llp1223_002.rs').read_text()
    for name,var in [('nan','nan_eq'),('mismatch','mismatch')]:
        (work/(name+'.contract')).write_text(suite.split('let '+var+' = r#"',1)[1].split('"#;',1)[0])
    pv=(cli/'tests/vnext/main.rs').read_text().split('fn compile_assert_holes_previews_capabilities()',1)[1]
    base=pv.split('let base = r#"',1)[1].split('"#;',1)[0]
    template=pv.split('let with_assert_preview_app = format!(',1)[1].split('r#"',1)[1].split('"#',1)[0]
    (work/'preview.contract').write_text(template.replace('{base}',base))
    cases=(cli/'tests/it/static_data_pages.rs').read_text()
    bad,fmt=re.search(r'for bad in (\[.*\]) \{\s+let src = format!\(\s+(".*")',cases).groups()
    (work/'original.rs').write_text(original+'\nconst BAD: &[&str] = &'+bad+';\n')
    (work/'route.txt').write_text(json.loads(fmt))
    artifacts=run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib','--message-format=json'],rust)
    files=[Path(f) for line in artifacts.splitlines() if line.startswith('{')
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    args=['--edition=2024','-O','-Cpanic=abort','harvest.rs','-L','native=.','-lstatic=assertions']
    for directory in sorted({p.parent for p in files}):
        args+=['-L','dependency='+str(directory)]
    for name in ['contract','contract_syntax','exact_route','icu_normalizer','icu_casemap','exact_plan','exact_core_eval','exact_num']:
        lib=next(p for p in files if p.name=='lib'+name+'.rlib' or p.name.startswith('lib'+name+'-'))
        args+=['--extern',name+'='+str(lib)]
    (work/'args').write_text('\n'.join(args)+'\n')
    (work/'harvest').unlink(missing_ok=True)
    run(2,'oracle',['rustc','@args'])
    if report['failed_steps']: raise RuntimeError('failed build')
    answers=run(2,'harvest',['./harvest'])
    vectors=root/'oracle/vectors.tsv'
    report['vectors']=len(answers.splitlines())
    if not vectors.exists() or answers!=vectors.read_text():
        raise ValueError('Rust answers differ from committed vectors')
    shutil.copyfile(vectors,work/'vectors.tsv')

def benchmark():
    samples=[]
    for i in range(5):
        pair={}
        for mode in (['rust','k'] if i%2==0 else ['k','rust']):
            darwin=sys.platform=='darwin'
            flags=['-l'] if darwin else ['-f','%M']
            s=run(2,f'{mode}_{i}',['/usr/bin/time',*flags,'./harvest',mode])
            ns,result=map(int,s.splitlines()[0].split())
            rss=int(re.search(r'(\d+)\s+maximum resident set size',s)[1])//1024 if darwin else int(s.splitlines()[1])
            pair[mode]=dict(ns=ns,checksum=result,rss_kib=rss)
        assert pair['rust']['checksum']==pair['k']['checksum']
        samples.append(pair)
        print(pair)
    (root/'baseline.json').write_text(json.dumps(samples,indent=2)+'\n')

def main():
    source=prepare()
    harvest()
    if bench:
        benchmark()
        return
    run(2,'replay',['python3','replay.py'])
    run(1,'wasm',[laser,'build','assertions.lsrk','--target=wasm32','--release','--lean',
        '--wasm-export','laser_cli_validate_segment','-o','assertions.wasm'])
    count=run(2,'wasm_cases',['node','wasm.js'])
    if count.endswith(' wasm comparisons\n'):
        report['rungs']['2'][-1]['passed']=int(count.split()[0])
    from values_mutations import mutations
    for name,before,after in mutations+[('segment','c==127','c==126'), ('typed','value<=9007199254740991','value<9007199254740991'), ('credit','count>CLI_MAX_STATIC_PAGES_PER_ROUTE','count>=CLI_MAX_STATIC_PAGES_PER_ROUTE'), ('claim','h[p+2]==owner','h[p+2]!=owner')]:
        assert source.count(before)==1,before
        (work/'assertions.lsrk').write_text(source.replace(before,after))
        run(2,'mutant_'+name,['python3','replay.py'],mutant=True)
    (work/'assertions.lsrk').write_text(source)

try:
    main()
except Exception as error:
    report['failed_steps'].append(clean(str(error)))
    raise
finally:
    if not bench:
        (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['failed_steps'])
sys.exit(bool(report['failed_steps']))
