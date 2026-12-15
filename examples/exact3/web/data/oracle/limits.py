"""Link the pinned plan and diagnostic libraries reported by Cargo itself."""
from pathlib import Path
import json,os,subprocess

def libraries(work):
    command=['cargo','build','--locked','--offline','--message-format=json','-p','exact-plan','-p','exact-diag']
    messages=subprocess.check_output(command,cwd=work/'linked',text=True)
    paths=set()
    libs={}
    for line in messages.splitlines():
        event=json.loads(line)
        if event.get('reason')!='compiler-artifact': continue
        for filename in event['filenames']:
            file=Path(filename)
            paths.add(file.parent)
            if file.suffix=='.rlib':
                libs[event['target']['name']]=file
    args=[arg for name in ['exact_plan','exact_diag','serde_json','serde'] for arg in ['--extern',name+'='+str(libs[name])]]
    return command,args+[arg for path in sorted(paths) for arg in ['-L','dependency='+str(path)]]

def compare(work,rust):
    command,args=libraries(work)
    source=(rust/'web/src/list_maximum.rs').read_text()
    original=work/'original_limit.rs'
    original.write_text(source[source.index('pub(crate) fn without_carrier('):source.index('pub(crate) fn visit(')])
    archive=work/'libapi.rlib'
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','api',
        '-L','native='+str(work),'-l','static=webdata',work/'webdata.rs','-o',archive],check=True)
    exe=work/'limit-comparison'
    subprocess.run(['rustc','--edition=2021','-O','oracle/limits.rs','-o',exe,
        '--extern','api='+str(archive),*args],
        env=dict(os.environ,ORIGINAL_LIMIT=str(original)),check=True)
    n=int(subprocess.check_output([exe]))
    assert n==432
    report={'command':'python3 -B oracle/limits.py','artifacts':' '.join(command),'matched':n}
    src=rust/'web/src'
    plan=(src/'app_data_rust_plan.rs').read_text()
    esm=(src/'app_data_esm.rs').read_text()
    events=(src/'events.rs').read_text()
    readers=work/'original_readers.rs'
    readers.write_text(plan[plan.index('#[derive(Debug, serde'):plan.index('impl Refusal')]+
        esm[esm.index('const FORBIDDEN_GLOBALS:'):esm.index('#[derive(Clone, Default)]')]+
        esm[esm.index('fn is_forbidden_prop_name('):esm.index('fn is_math_ident(')]+
        esm[esm.index('fn apply_edits('):esm.index('pub(crate) fn source_arguments(')]+
        esm[esm.index('pub(crate) fn wire('):esm.index('/// Check that all `app.ts` resource rows')]+
        'mod active {pub mod events {'+events[events.index('pub(crate) fn replace_once('):
        events.index('/// The runner appends carried values')]+ '}}')
    generated=work/'generated-readers'
    subprocess.run(['rustc','--edition=2021','-O','oracle/generated.rs','-o',generated,
        '--extern','api='+str(archive),*args],env=dict(os.environ,ORIGINAL_READERS=str(readers)),check=True)
    matched=int(subprocess.check_output([generated]))
    assert matched>=1_000_000
    report['generated']={fn:matched for fn in ['reads','rust_specialize','refusal','location','file','apply_edits','conforms',
        'entry_evaluate','remember','lookup','orders','admit_resources','page_calls','type_sources','forbidden','import','encode_arg','wire','wire_route_gates','catalog','type_id','answer_store','answer_get']}
    (work/'limits.json').write_text(json.dumps(report)+'\n')
    return n

if __name__=='__main__':
    print(compare(Path(os.environ['CARGO_TARGET_DIR'])/'webdata',Path(os.environ['RUST_TREE'])))
