"""Wire K's synchronous build tickets into the pinned producers."""
from pathlib import Path


def workflow(src):
    here=Path(__file__).parent
    p=src/'build.rs'
    body=p.read_text()
    a=body.index('pub(crate) const USAGE:')
    b=body.index('    match contract::preflight',a)
    body=body[:a]+'''pub(crate) fn preflight(app:&str, json:bool, target:Option<&str>) -> ExitCode {
'''+body[b:]
    a=body.index('struct Options')
    b=body.index('fn parent(',a)
    body=body[:a]+body[b:]
    a=body.index('fn build_entry(')
    b=body.index('    let dir = parent',a)
    body=body[:a]+'''fn build_entry(options:&Options,kind:&str,effects:&mut Effects)->ExitCode {
    let (input,json)=(options.get(0).unwrap(),options.has(1));
'''+body[b:]
    body=body.replace('kind, options.target)', 'kind, options.get(7))')
    a=body.index('    let warnings = if options.errors_only')
    b=body.index('    let bytes = entry.plan.encode()',a)
    body=body[:a]+'''    effects.done(0);
    let mut op=effects.request();
    let mut warnings=Vec::new();
    if op==43 {
        warnings=contract::snapshot::entry_build_warnings(dir,&manifest,kind,entry);
        effects.done(0);
        op=effects.request();
    }
    assert_eq!(op,44);
    let output=options.path(effects.ticket[4]);
'''+body[b:]
    a=body.index('    if json {',body.index('let output=options.path('))
    body=body[:a]+'''    effects.done(0);
    assert_eq!(effects.request(),45);
    let code=effects.finish();
'''+body[a:].replace('[], &warnings, true, 0','[], &warnings, true, code',1)
    a=body.index('pub(super) fn run(')
    b=body.index('    // A game',a)
    body=body[:a]+(here/'start.rs').read_text()+body[b:]
    a=body.index('    if let Some(errors) = target.and_then')
    b=body.index('    if json {\n        // A complete',a)
    body=body[:a]+(here/'effects.rs').read_text()+body[b:].replace('[], &warnings, true, 0','[], &warnings, true, code',1)
    p.write_text(body)
    p=src/'build/ts.rs'
    p.write_text(p.read_text().replace('options.dep_root','options.get(6)').replace('options.dev','options.has(16)').replace('options.skip_typecheck','options.has(32)'))
