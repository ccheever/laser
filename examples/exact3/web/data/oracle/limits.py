"""Link the pinned plan and diagnostic libraries reported by Cargo itself."""
from pathlib import Path
import json,os,subprocess

class Difference(Exception):
    pass


def compare(work,rust):
    # Keep the example in the disposable workspace. Cargo chooses every
    # dependency and the executable, including profile-specific artifacts.
    import hashlib
    digest=hashlib.sha256((work/'libwebdata.a').read_bytes()).hexdigest()
    command=['cargo','rustc','--locked','--offline','--message-format=json-render-diagnostics',
        '-p','exact-static-web','--example','web_data_comparison']
    source=(rust/'web/src/list_maximum.rs').read_text()
    original=work/'original_limit.rs'
    original.write_text(source[source.index('pub(crate) fn without_carrier('):source.index('pub(crate) fn visit(')])
    archive=work/('libapi-'+digest+'.rlib')
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','api',
        '-L','native='+str(work),'-l','static=webdata',work/'webdata.rs','-o',archive],check=True)
    src=rust/'web/src'
    plan=(src/'app_data_rust_plan.rs').read_text()
    esm=(src/'app_data_esm.rs').read_text()
    events=(src/'events.rs').read_text()
    resource=(src/'resource.rs').read_text()
    sanitize=(src/'sanitize.rs').read_text()
    quote=resource[resource.index('pub(crate) fn quote('):resource.index('pub(crate) fn link_color(')]
    escape=sanitize[sanitize.index('pub fn escape_inline_script('):]
    escape=escape[:escape.index('\n}')+2]
    row=esm[esm.index('    Ok(format!(',esm.index('pub(crate) fn resource_row(')):]
    row=row[:row.index('\n}')].strip()[3:-1]
    row=row.replace('crate::mutation::resource_gate(&gates, &initial)','"1"')
    checker=(src/'app_data_types.rs').read_text()
    diagnostics=(src/'diagnostic.rs').read_text()
    evaluator=(src/'app_data_rust.rs').read_text()
    fragment=evaluator[evaluator.index('    let mut d = Diagnostic::new('):evaluator.index('pub(super) fn specialize(')]
    fragment=fragment.replace('crate::provenance::declared(map, at, app).ok().flatten()', 'range')
    readers=work/'original_readers.rs'
    readers.write_text('mod sanitize {'+escape+'}'+quote+
        'fn original_row(source_name:&str,deferred:&str,initial:&str,encoded_args:&str,decode:&str)->String{'+row+'}'+
        plan[plan.index('#[derive(Debug, serde'):plan.index('impl Refusal')]+
        esm[esm.index('const FORBIDDEN_GLOBALS:'):esm.index('#[derive(Clone, Default)]')]+
        esm[esm.index('fn is_forbidden_prop_name('):esm.index('fn is_math_ident(')]+
        esm[esm.index('fn apply_edits('):esm.index('pub(crate) fn source_arguments(')]+
        esm[esm.index('pub(crate) fn wire('):esm.index('/// Check that all `app.ts` resource rows')]+
        'mod web_original {use exact_diag::{Applicability,Class,Diagnostic,Fix,Id,Severity};'+
        diagnostics[diagnostics.index('pub(crate) const INPUT:'):diagnostics.index('pub(crate) const URL_CONTINUITY:')]+
        diagnostics[diagnostics.index('pub(crate) fn refusal('):diagnostics.index('pub(crate) fn compiler_refusal(')]+
        checker[checker.index('pub(crate) const SKIPPED:'):checker.index('pub(crate) fn check(')]+'}'+
        'fn original_diagnostic(error:Refusal,source:&str,range:Option<exact_diag::Range>)->Box<exact_diag::Diagnostic>{use exact_diag::{Applicability,Class,Diagnostic,Fix,Id,Severity};'+fragment+
        'mod active {pub mod events {'+events[events.index('pub(crate) fn replace_once('):
        events.index('/// The runner appends carried values')]+ '}}')
    example=work/'linked/web/examples/web_data_comparison.rs'
    example.parent.mkdir(exist_ok=True)
    env=dict(os.environ,ORIGINAL_LIMIT=str(original),ORIGINAL_READERS=str(readers),
        DATA_GENERATED=str(Path('oracle/generated.rs').resolve()),
        DATA_LIMITS=str(Path('oracle/limits.rs').resolve()))
    example.write_text('mod diagnostics { include!(env!("DATA_LIMITS")); }\n'
        'include!(env!("DATA_GENERATED"));\n'
        'fn main() { diagnostics::run(); generated(); }\n')
    try:
        args=command+['--','-Copt-level=2','--extern','api='+str(archive)]
        messages=subprocess.check_output(args,cwd=work/'linked',env=env,text=True)
        events=map(json.loads,messages.splitlines())
        exe,=[e['executable'] for e in events if e.get('reason')=='compiler-artifact'
            and e['target']['name']=='web_data_comparison' and e.get('executable')]
        p=subprocess.run([exe],capture_output=True,text=True)
        if p.returncode:
            print(p.stderr,flush=True)
            if 'assertion ' in p.stderr and 'failed' in p.stderr:
                raise Difference('generated comparison failed')
            p.check_returncode()
        n,edges,matched=map(int,p.stdout.splitlines())
    finally:
        example.unlink()
    assert n==432 and edges==len(Path('oracle/ignored.tsv').read_text().splitlines())
    report={'command':'python3 -B oracle/limits.py','artifacts':' '.join(command),
            'archive_sha256':digest,'matched':n,'ignored_vectors':edges}
    assert matched>=1_000_000
    report['generated']={fn:matched for fn in ['reads','rust_specialize','refusal','ignored_input','resource_row','location','file','apply_edits','conforms',
        'entry_evaluate','remember','lookup','orders','admit_resources','page_calls','type_sources','forbidden','import','encode_arg','wire','wire_route_gates','catalog','type_id','answer_store','answer_get','active_resource_inputs','files','report','type_report']}
    (work/'limits.json').write_text(json.dumps(report)+'\n')
    return n

if __name__=='__main__':
    print(compare(Path(os.environ['CARGO_TARGET_DIR'])/'webdata',Path(os.environ['RUST_TREE'])))
