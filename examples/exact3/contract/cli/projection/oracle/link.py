from pathlib import Path
import re, os, json, shutil, subprocess

def prepare(work,cli,artifacts):
    deps=work/'deps'
    deps.mkdir(exist_ok=True)
    ext={}
    for line in artifacts.splitlines():
        if not line.startswith("{"):continue
        obj=json.loads(line)
        if obj['reason']!='compiler-artifact':continue
        for f in map(Path,obj['filenames']):
            if f.suffix not in ('.rlib','.so','.dylib'):continue
            dest=deps/f.name
            if dest.is_symlink():dest.unlink()
            dest.symlink_to(f)
            ext[obj['target']['name']]=f
    cases=(cli/'tests/it/tests_decl.rs').read_text()
    names=re.findall(r'#\[test\]\s+fn (\w+)\(',cases)
    assert len(names)==cases.count('#[test]')
    (work/'cases.rs').write_text(cases.replace('#[test]','')+'\npub fn run(){\n'+'\n'.join(name+'();' for name in names)+'\n}\n')
    src=(cli/'tests/compiled_components/reviewed.rs').read_text()
    (work/'reviewed.rs').write_text(src[:src.index('mod checks')])
    (work/'badge.contract').write_text(src.split('use contract::resolved_use::UseViews;')[1].split('r#"')[1].split('"#;')[0])
    (work/'login.contract').write_text(json.loads(re.search(r'let src = (".*");',cases)[1]))
    for f in [*Path('oracle/adapter').glob('*.rs'),Path('oracle/harvest.rs'),Path('oracle/extra.rs'),Path('oracle/probes.rs'),Path('oracle/generated.rs'),Path('oracle/writers.rs'),Path('oracle/timing.rs')]:
        shutil.copy(f,work)
    q=(cli/'src/tests_json.rs').read_text()
    (work/'harvest.rs').write_text(Path('oracle/harvest.rs').read_text()+q[q.index('fn q('):q.index('/// The tests')])
    # Only the differential harness observes publications. Cargo gets the
    # original bindings unchanged. Record the actual native output loan.
    api=(work/'abi/projection.rs').read_text()
    api=api.replace('pub mod ffi {',"""pub mod ffi {
type Publication = (&'static str, usize, usize);
thread_local! {
    static LAST: std::cell::Cell<Option<Publication>> = const { std::cell::Cell::new(None) };
}
pub fn take_publication() -> Option<Publication> { LAST.take() }
""")
    for kind in ('tests_json','authored_json'):
        start=api.index('pub fn cli_'+kind+'(')
        end=api.index('\n}',start)
        at=api.index('    Ok(out_ret)',start,end)
        assert 'laser_cli_'+kind+'(' in api[start:at]
        api=api[:at]+f'    if out_ret>0 {{ LAST.set(Some(("{kind}", dst.as_ptr() as usize, out_ret as usize))); }}\n'+api[at:]
    (work/'projection.rs').write_text(api)
    flags=['rustc','--edition=2024','-Cpanic=abort','-O']
    args=[*flags,'--crate-type=rlib','projection.rs','-Lnative=.','-lstatic=projection']
    cmd=[*flags,'harvest.rs','-Ldependency=deps','--extern','projection=libprojection.rlib']
    for lib in ('contract','contract_syntax','serde_json','exact_plan'):
        cmd+=['--extern',('reference' if lib=='contract' else lib)+'='+str(ext[lib])]
    return names,args,cmd

