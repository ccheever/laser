"""Seed bypasses in a separate compile of the adapter, never the Rust tests."""
import json,os,re,shutil,subprocess
from pathlib import Path

# Only the probe links the instrumented ABI and the original Rust modules.
# A call to a helper such as cli_handled does not prove picker admission ran.
calls={
    'picker_handled':'cli_handled',
    'picker_check_manifest':'cli_picker_check_manifest',
    'terminal_admission':'cli_admission',
    'terminal_check':'cli_terminal_check',
    'orientationlock_check_manifest':'cli_check_manifest',
    'watch_admits':'cli_watch_admits',
    'watch_admits_prop':'cli_watch_admits_prop',
    'watch_check':'cli_watch_check',
    'watch_compile_watch':'cli_compile_watch',
    'watch_compile_watch_with_sites':'cli_compile_watch_with_sites',
    'watch_compile_loaded_watch':'cli_compile_loaded_watch',
}


def instrument(work):
    abi=(work/'abi/profiles.rs').read_text()
    for i,fn in enumerate(calls.values()):
        start=abi.index('pub fn '+fn+'(')
        brace=abi.index('{',start)+1
        abi=abi[:brace]+f'crate::VISITS.fetch_or(1 << {i}, std::sync::atomic::Ordering::Relaxed);'+abi[brace:]
    abi+="""
static VISITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub fn visited(name: &str) -> bool {
    let bit = match name {
"""
    for i,key in enumerate(calls):
        abi+=f'        "{key}" => {i},\n'
    abi+='        _ => unreachable!(),\n    };\n'
    abi+='    VISITS.load(std::sync::atomic::Ordering::Relaxed) & (1 << bit) != 0\n}\n'
    (work/'probe_abi.rs').write_text(abi)


def probe(work,rust,oracle,run):
    src=rust/'contract/cli/src'
    temp=work/'probe/contract/cli/src'
    temp.mkdir(parents=True,exist_ok=True)
    # Preserve include_str! paths. Only four modules and the probe are local.
    for parent,skip,folder in [(rust,'contract',temp.parents[2]),(rust/'contract','cli',temp.parents[1]),
                               (src.parent,'src',temp.parent),(src,'lib.rs',temp)]:
        for child in parent.iterdir():
            if child.name in (skip,'target','.git','profile_view.rs'): continue
            dest=folder/child.name
            if not dest.exists() and not dest.is_symlink(): dest.symlink_to(child)
    entries=[]
    originals=''
    for name in ['picker','terminal','orientationlock','watch']:
        path=temp/(name+'.rs')
        originals+=f'#[path={json.dumps(str(src/path.name))}] mod stock_{name};\n'
        if path.is_symlink(): path.unlink()
        text=(oracle/'adapter'/path.name).read_text()
        for func in re.findall(r'(?m)^pub(?:\(\w+\))? fn (\w+)\(',text):
            key=name+'_'+func
            entries.append(key)
            result={'admission':'None','handled':'Vec::new()','admits':'false','admits_prop':'false'}.get(func,'Ok(())')
            if func.startswith('compile_'):result='Err(vec![])'
            at=text.index('{',text.index('fn '+func+'('))+1
            code='if std::env::args().nth(2).as_deref()==Some("'+key+'"){return '+result+';}'
            text=text[:at]+code+text[at:]
        path.write_text(text)
    (temp/'profile_view.rs').write_text(''.join((oracle/'adapter'/n).read_text() for n in ('view.rs','run.rs')))
    assert sorted(entries)==sorted(calls)
    instrument(work)
    probes=(oracle/'bypass.rs').read_text()
    stock=probes[probes.index('fn profile_probe'):probes.index('trait ProfileProbe')]
    stock=stock.replace('fn profile_probe', 'fn stock_probe')
    stock=re.sub(r'\b(picker|terminal|orientationlock|watch)::',r'stock_\1::',stock)
    (temp/'lib.rs').write_text((src/'lib.rs').read_text()+'\nmod profile_view;\n'+originals+stock+probes)
    artifacts=[json.loads(l) for l in (work/'rust.log').read_text().splitlines() if l.startswith('{')]
    libs={a['target']['name']:f for a in artifacts if a.get('reason')=='compiler-artifact'
          for f in a['filenames'] if f.endswith('.rlib') and (a['target']['name']!='serde' or 'alloc' in a['features']) and (a['target']['name']!='serde_json' or 'raw_value' in a['features'])}
    run(2,'probe_link',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
                        'probe_abi.rs','-L','native=.','-l','static=profiles','-o','libprobe_k.rlib'])
    args=['--edition=2021','--crate-name','probe','--extern','cli_k=libprobe_k.rlib',str(temp/'lib.rs'),
          '-L','native=.','-o','probe_cli','--cfg','feature="ts-imports"']
    for folder in sorted({Path(f).parent for a in artifacts if a.get('reason')=='compiler-artifact'
                          for f in a['filenames'] if f.endswith(('.rlib','.so','.dylib'))}):
        args.extend(['-L','dependency='+str(folder)])
    for key,f in libs.items():
        if key!='contract':args.extend(['--extern',key+'='+f])
    os.environ['CARGO_MANIFEST_DIR']=str(src.parent)
    (work/'probe.args').write_text('\n'.join(args)+'\n')
    run(2,'compile_probe',['rustc','@probe.args'])
    for key in entries:
        run(2,'control_'+key,['./probe_cli',key])
        run(2,'bypass_'+key,['./probe_cli',key,key],reject=key)
        run(2,'skip_'+key,['./probe_cli',key,'stock'],reject='skipped '+key)
    return len(entries)
