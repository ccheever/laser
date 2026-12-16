from pathlib import Path
import json, os, platform, re, shlex, shutil, subprocess, sys, resource
resource.setrlimit(resource.RLIMIT_CORE,(0,0))

root=Path.cwd()
rust=Path(os.environ['RUST_TREE']).resolve() if os.environ.get('RUST_TREE') else None
repo=root.parents[4]
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'assertions'
work.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(work)
laser=os.environ['LASER']
from join import modules, join
phase=sys.argv[1] if len(sys.argv)>1 else 'all'
assert phase in ('all','bench','differential','suites','audit','gate','k')
bench=phase=='bench'
def pin(name,key):
    if 'KPORT' in os.environ:
        return subprocess.check_output(['cat',Path(os.environ['KPORT'])/name],text=True).strip()
    return os.environ[key]

report=dict(host=platform.platform(),compiler_pin=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
            exact3_pin=pin('exact3-pin','EXACT3_PIN'),rungs={'1':[],'2':[],'3':[]},failed_steps=[])
def clean(s):
    for path,short in [(work,'$WORK'),(Path(os.environ['CARGO_TARGET_DIR'])/'assertions','$WORK'),(root.parent/'oracle','$CLI_ORACLE'),(root,'$GROUP'),(rust,'$RUST_TREE'),(laser,'$LASER'),(target,'$CARGO_TARGET_DIR'),(repo,'$REPO')]:
        if path is None: continue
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
        failure=re.search(r'AssertionError \[ERR_ASSERTION\]: (test_cli_\w+)',s)
        ok=p.returncode==1 and failure is not None
        if failure: entry['failing_case']=failure[1]
        elif p.returncode==1 and s.startswith('{'):
            replay=json.loads(s)
            for item in replay['entries']:
                for test in item.get('tests',[]):
                    if item['status']=='complete' and test['status']=='failed':
                        entry['failing_case']=test['name']
                        ok=True
                        break
        entry['refused']=ok
    if name.startswith(('skip_cli_','skip_cl_')):
        skipped=name[len('skip_'):]
        ok=p.returncode!=0 and 'early return '+skipped+'\n' in s and 'panicked at' in s
        entry['refused']=ok
    if name.startswith('change_route_'):
        field=name.removeprefix('change_route_')
        expected={'owner':'err.message.contains("first")','slug':'static route before literal'}[field]
        ok=(p.returncode!=0 and 'changed route '+field in s and expected in s
            and 'test result: FAILED.' in s and 'running 1 test' in s and 'index out of bounds' not in s)
        entry['refused']=ok
    if name.startswith('change_query_'):
        field=name.removeprefix('change_query_')
        expected={'file':'parts.contract','providers':'expected App in providedBy'}[field]
        ok=(p.returncode!=0 and 'changed query '+field in s and expected in s
            and 'test result: FAILED.' in s and 'running 1 test' in s and 'index out of bounds' not in s)
        entry['refused']=ok
    if name.startswith('change_id_'):
        ok=(p.returncode!=0 and 'changed diagnostic ID' in s and 'test result: FAILED.' in s
            and 'running 1 test' in s and 'index out of bounds' not in s)
        entry['refused']=ok
    if name.startswith('replace_cli_'):
        ok=p.returncode!=0 and 'changed answer '+name[8:]+'\n' in s and 'panicked at' in s
        entry['refused']=ok
    if name.startswith(('omit_cli_','omit_cl_')):
        skipped=name[len('omit_'):]
        ok=(p.returncode!=0 and 'omitted '+skipped+'\n' in s
            and 'test result: FAILED.' in s and 'running 1 test' in s)
        entry['refused']=ok
    if not ok:
        entry['output']=clean(s[-1600:])
        report['failed_steps'].append(name)
        print(entry['output'])
    return s

def prepare():
    if phase!='k':
        report['rustc_version']=run(2,'rustc',['rustc','--version']).strip()
        assert report['rustc_version'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    vendor=run(1,'vendor',['python3','../../../base/refresh.py','vendor/base'],root)
    latest=max((root/'../../../base/snapshot').glob('[0-9][0-9][0-9]'))
    report['base_snapshot']=latest.name
    print(clean(vendor))
    (work/'vendor/base').mkdir(parents=True,exist_ok=True)
    for p in (root/'vendor/base').glob('*.lsrk'):
        assert p.read_bytes()==(latest/p.name).read_bytes(),p.name
        shutil.copyfile(p,work/p.name)
        shutil.copyfile(p,work/'vendor/base'/p.name)
    from join import stage_shared
    stage_shared(root,work)
    shutil.copyfile(root/'payload_rows.lsrk',work/'payload_rows.lsrk')
    shutil.copyfile(root.parent/'shared/oracle/wasm.js',work/'fast.js')
    for p in ('adapter/links.rs','provenance_cases.rs','provenance_test.lsrk','shared_cases.rs','seams_test.lsrk','leases_test.lsrk','links_test.lsrk','adapter/payload.rs','payload.js','payload_test.lsrk','selection_test.lsrk','matches_test.lsrk','adapter/refs_input.rs','turns_test.lsrk','flow_test.lsrk','pass_test.lsrk','pass_cases.py','generated.rs','join.py','audit_run.py','replay.py','pages_test.lsrk','values_test.lsrk','scenario_test.lsrk','preview_test.lsrk','why_test.lsrk','messages_test.lsrk','errors_test.lsrk','harvest_scenarios.rs','harvest_preview.rs','harvest_why.rs','adapter/edges.rs','adapter/preview_input.rs','wasm.js','harvest.rs','harvest_pages.rs','harvest_values.rs','adapter/slot_bytes.rs','adapter/value.rs'):
        shutil.copyfile(root/'oracle'/p,work/Path(p).name)
    for name in modules:
        (work/name).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(root/name,work/name)
    source=join(work)
    declarations=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',source,re.M)
    assert len(set(declarations))==len(declarations),'duplicate joined declaration'
    report['declarations']=len(declarations)
    (work/'assertions.lsrk').write_text(source)
    run(1,'verify',[laser,'verify','assertions.lsrk','--lean'])
    run(1,'build',[laser,'build','assertions.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libassertions.a'])
    return source

def harvest():
    run(2,'unicode_build',['rustc','--edition=2024',root/'oracle/debug_table.rs','-O','-o','debug_table'])
    table=run(2,'unicode',['./debug_table'])
    assert table==(work/'vendor/core_eval/debug_ranges.lsrk').read_text(),'Unicode debug table differs'
    cli=rust/'contract/cli'
    page=(cli/'src/route_pages.rs').read_text()
    original='use contract_syntax::{File,RouteParamKindAst};\n'
    original+=page[page.index('pub(crate) const'):page.index('/// Evaluate and validate')]
    original+=page[page.index('fn validate_segment'):page.index('fn pages_err')]
    vn=(cli/'src/vnext.rs').read_text()
    scenario=(cli/'src/assert_scenarios.rs').read_text()
    original+=vn[vn.index('pub(crate) fn format_value'):vn.index('fn eval_code')]
    original+=scenario[scenario.index('fn format_snapshot'):scenario.index('fn check_state_invariants')]
    original+="""
use exact_plan::{Plan,SlotsId};
use exact_core_eval::{lower,run,Scope,Step,Trap};
use std::rc::Rc;
use contract_syntax::{Expr,Component,Span};
use contract::CompileError;
"""
    # Keep the private reference methods intact. Only the unrelated
    # source-loader and session fields are excluded from these owners.
    source=(cli/'src/sources.rs').read_text()
    cx=(cli/'src/cx.rs').read_text()
    original+="""mod pinned {
use super::*;
use std::path::{Path,PathBuf};
use exact_core_eval::Scope as EvalScope;
pub struct Paths {pub paths: Vec<PathBuf>}
impl Paths {
"""
    original+=source[source.index('    pub(crate) fn paths(&self'):source.index('    pub(crate) fn relocate')]
    original+=source[source.index('    pub(crate) fn path(&self, span:'):source.index('/// Check authored component')]
    original+="""
pub struct Overlays {pub contract_overlays:BTreeMap<PathBuf,std::sync::Arc<str>>}
impl Overlays {
"""
    original+=cx[cx.index('    pub(crate) fn held_contract_text'):cx.index('    /// Look up an overlaid Contract source text by path')]
    original+='}\n'+vn[vn.index('pub(crate) struct PureAssertScope'):vn.index('/// Format an')]+ '}\n'
    original+="""
use std::path::Path;
mod sources {pub type Sources=super::pinned::Paths;}
"""
    original+=vn[vn.index('struct ProvenanceCtx'):vn.index('fn collect_why_matches')]
    original+='fn source_links(file:&File)->(BTreeMap<String,Vec<String>>,BTreeMap<String,Vec<String>>) {\n'
    original+=vn[vn.index('    // Precompute cross-file'):vn.index('    // Top-level `fn`.')]
    original+='    (providers_of,injectors_of)\n}\n'
    original+=vn[vn.index('pub(crate) fn assert_err'):vn.index('/// Evaluate all top-level')]
    original+=vn[vn.index('fn collect_action_footprint('):]
    original+=scenario[scenario.index('const MAX_ASSERT'):scenario.index('/// Evaluate every')]
    original+=scenario[scenario.index('fn check_expr_purity'):scenario.index('fn stmts_use_route')]
    original+=scenario[scenario.index('fn find_lifted_action'):scenario.index('fn snapshot_slots')]
    fixture=scenario[scenario.index('let mut plan = Plan::default()'):scenario.index('let mut sc = PureScenario::boot(plan)')]
    (work/'snapshot.rs').write_text('fn fixture() -> Plan {\n'+fixture+'plan\n}\n')
    suite=(cli/'tests/vnext/llp1223_002.rs').read_text()
    inner=suite.split("fn llp1223_pure_component_state_asserts()",1)[1]
    base=inner.split('let base = r#"',1)[1].split('"#;',1)[0]
    for name in ('bad_expect','bad_requires','with_scenarios'):
        template=inner.split('let '+name+' = format!(',1)[1].split('r#"',1)[1].split('"#',1)[0]
        (work/(name+'.contract')).write_text(template.replace('{base}',base))
    (work/'picker.contract').write_text(base)
    # Copy the exact private scenario diagnostic templates from the Rust pin.
    fmt=re.findall(r'format!\(\s*(".*?")',scenario[scenario.index('let mut turns = 0usize;'):scenario.index('fn check_component_purity')])
    selectors=['exceeded','precondition failed','failed to evaluate argument','non-finite numeric',
               'not found in scenario','action trapped','evaluate `expect` at','evaluate `expect` rhs',
               'expected `{}`, got','incomparable values','evaluated to `{}`']
    forms=[next(t for t in fmt if key in t) for key in selectors]
    args=[',action','','',',format_value(lhs)','','','','',',format_value(rhs),format_value(lhs)',',format_value(lhs),format_value(rhs)',',format_value(lhs)']
    (work/'turn_fmt.rs').write_text("match code {"+''.join(f'{n}=>format!({t}{a}),' for n,(t,a) in enumerate(zip(forms,args),1))+'_=>unreachable!()}')
    for name,var in [('nan','nan_eq'),('mismatch','mismatch')]:
        (work/(name+'.contract')).write_text(suite.split('let '+var+' = r#"',1)[1].split('"#;',1)[0])
    pv=(cli/'tests/vnext/main.rs').read_text().split('fn compile_assert_holes_previews_capabilities()',1)[1]
    base=pv.split('let base = r#"',1)[1].split('"#;',1)[0]
    template=pv.split('let with_assert_preview_app = format!(',1)[1].split('r#"',1)[1].split('"#',1)[0]
    (work/'preview.contract').write_text(template.replace('{base}',base))
    cases=(cli/'tests/it/static_data_pages.rs').read_text()
    for name,fragment in [('element','({raw:?}): {msg}'),('redirect','collides with a declared'),('encode','is not a valid URL segment')]:
        line=next(x.strip().rstrip(',') for x in page.splitlines() if fragment in x)
        (work/(name+'.fmt')).write_text(json.loads(line))
    for name,marker in [('duplicate','// 4. Case-folded'),('literal','// 5. Collision with literal'),
                        ('badtype','// 6. Typed param'),('crossing','let crossing =')]:
        (work/(name+'.contract')).write_text(cases.split(marker,1)[1].split('r#"',1)[1].split('"#',1)[0])
    for n,marker in enumerate(('failed to decode `pages=`','trapped during compile-time','must evaluate to a list','exceeding the per-route','static `pages=` routes exceed','non-string value at index'),20):
        line=next(x.strip().rstrip(',') for x in page.splitlines() if marker in x)
        (work/f'page{n}.fmt').write_text(json.loads(line))
    bad,fmt=re.search(r'for bad in (\[.*\]) \{\s+let src = format!\(\s+(".*")',cases).groups()
    (work/'original.rs').write_text(original+'\nconst BAD: &[&str] = &'+bad+';\n')
    (work/'route.txt').write_text(json.loads(fmt))
    artifacts=run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib','--message-format=json'],rust)
    files=[Path(f) for line in artifacts.splitlines() if line.startswith('{')
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    args=['--edition=2024','-O','-Cpanic=abort','harvest.rs','-L','native=.','-lstatic=assertions']
    for directory in sorted({p.parent for p in files}):
        args+=['-L','dependency='+str(directory)]
    for name in ['contract','contract_syntax','exact_route','icu_normalizer','icu_casemap','exact_plan','exact_core_eval','exact_num','serde_json']:
        lib=next(p for p in files if p.name=='lib'+name+'.rlib' or p.name.startswith('lib'+name+'-'))
        args+=['--extern',name+'='+str(lib)]
    (work/'args').write_text('\n'.join(args)+'\n')
    (work/'harvest').unlink(missing_ok=True)
    from skip import instrument
    report['bindings']=instrument(work)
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

def gate():
    env=dict(os.environ,npm_config_cache=str(work/'npm'),npm_config_offline='true',
             npm_config_update_notifier='false')
    log=run(1,'repository_gate',['npm','run','check'],repo,env=env)
    entry=report['rungs']['1'][-1]
    entry['output']=clean(log[-550:])
    report['repository_gate']=entry.copy()
    if entry['exit']==0 and 'All checks passed' not in log:
        report['failed_steps'].append('missing repository gate result')

def main():
    if phase=='gate':
        gate()
        return
    source=prepare()
    if phase=='k':
        shutil.copyfile(root/'oracle/vectors.tsv',work/'vectors.tsv')
        report['vectors']=len((work/'vectors.tsv').read_text().splitlines())
        replay()
        wasm(source)
        return
    harvest()
    if bench:
        benchmark()
        return
    if phase in ('all','differential'):
        differential(source)
    if phase in ('all','audit'):
        from audit import audit
        audit(root,work,run,report,modules,sys.argv[2:])
    if phase in ('all','suites'):
        from suites import suites
        suites(root,work,rust,run,report)
    if phase=='all': gate()

def replay():
    s=run(2,'replay',['python3','replay.py'])
    if '3-arm parity' not in s or not report['rungs']['2'][-1].get('passed'):
        report['failed_steps'].append('missing K replay')
def differential(source):
    replay()
    growth=run(2,'link_growth',['./harvest','links'])
    fields=('components','builds','answers','rust_ns','k_ns')
    samples=[dict(zip(fields,map(int,row.split()))) for row in growth.splitlines() if re.fullmatch(r'\d+( \d+){4}',row)]
    report['rungs']['2'][-1]['samples']=samples
    if [(x['components'],x['builds']) for x in samples]!=[(1000,2),(4000,2),(16000,2)]:
        report['failed_steps'].append('missing or repeated link builds')
    generated=run(2,'generated',['./harvest','generated','1000000'])
    match=re.search(r'seed (\w+) generated (\d+) short (\d+)',generated)
    if not match or int(match[2])<1000000:
        report['failed_steps'].append('missing generated comparison')
    else:
        report['rungs']['2'][-1].update(seed=match[1],iterations=int(match[2]),short=int(match[3]))
    for number,name in enumerate(report['bindings'],1):
        run(2,'skip_'+name,['./harvest','generated','128',str(number)])
    from skip import REPLACEMENTS
    for number,name in enumerate(REPLACEMENTS,1001):
        run(2,'replace_'+name,['./harvest','generated','128',str(number)])
    wasm(source)
    from targeted import targeted
    targeted(root,work,run,report,modules)

def wasm(source):
    exports=re.findall(r'@export_abi\npub fn (cli?_\w+)\(',source)
    flags=[arg for name in exports for arg in ('--wasm-export','laser_'+name)]
    (work/'assertions.wasm').unlink(missing_ok=True)
    run(1,'wasm',[laser,'build','assertions.lsrk','--target=wasm32','--release','--lean',
        *flags,'-o','assertions.wasm'])
    count=run(2,'wasm_cases',['node','wasm.js'])
    if count.endswith(' wasm comparisons\n'):
        report['rungs']['2'][-1]['passed']=int(count.split()[0])
    if report['rungs']['2'][-1].get('passed')!=report['vectors']:
        report['failed_steps'].append('missing wasm vectors')

    # The lead's Wasm runner reloads views after an arena grows memory.
    cases=(work/'seams_test.lsrk').read_text()+'\n'+(work/'provenance_test.lsrk').read_text()
    tests=re.findall(r'^pub fn (test_cli_\w+)\(\) -> bool:',cases,re.M)
    assert tests
    (work/'shared_checks.lsrk').write_text(join(work,['seams.lsrk','provenance_pass.lsrk'])+'\n'+cases)
    flags=[arg for name in tests for arg in ('--wasm-export','laser_'+name)]
    (work/'shared_checks.wasm').unlink(missing_ok=True)
    run(1,'shared_wasm',[laser,'build','shared_checks.lsrk','--target=wasm32','--release','--lean',
        *flags,'-o','shared_checks.wasm'])
    result=run(2,'shared_cases',['node',root.parent/'shared/oracle/wasm.js','shared_checks.wasm',*tests])
    report['rungs']['2'][-1].update(passed=len(result.splitlines()),total=len(tests))
    if result.splitlines()!=tests:
        report['failed_steps'].append('missing shared Wasm checks')

try:
    main()
except Exception as error:
    report['failed_steps'].append(clean(str(error)))
    raise
finally:
    if not bench:
        output=root/'evidence.json' if phase=='all' else work/(phase+'.json')
        output.write_text(json.dumps(report,indent=2)+'\n')
    print(report['failed_steps'])
sys.exit(bool(report['failed_steps']))
