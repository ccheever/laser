"""Seed bypasses in a separate compile of the adapter, never the Rust tests."""
import json,os,re,shutil,subprocess
from pathlib import Path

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
    for name in ['picker','terminal','orientationlock','watch']:
        path=temp/(name+'.rs')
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
    (temp/'lib.rs').write_text((src/'lib.rs').read_text()+'\nmod profile_view;\n'+(oracle/'bypass.rs').read_text())
    artifacts=[json.loads(l) for l in (work/'rust.log').read_text().splitlines() if l.startswith('{')]
    libs={a['target']['name']:f for a in artifacts if a.get('reason')=='compiler-artifact'
          for f in a['filenames'] if f.endswith('.rlib') and (a['target']['name']!='serde' or 'alloc' in a['features']) and (a['target']['name']!='serde_json' or 'raw_value' in a['features'])}
    run(2,'probe_link',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
                        'abi/profiles.rs','-L','native=.','-l','static=profiles','-o','libprobe_k.rlib'])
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
    return len(entries)
