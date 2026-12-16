"""Compile the real adapter plus probes, then require each bypass to fail."""
import os
import re
import subprocess
from pathlib import Path

def controls(work, compile_program, run):
    abi=Path(os.environ['JIC_ABI'])
    code=abi.read_text()
    adapter=Path('oracle/adapter/lib.rs').read_text()
    names=sorted(set(re.findall(r'k::(jic_\w+)\(',adapter)))
    entries=re.findall(r'pub fn (\w+)\(',adapter)
    early={
        'admit':'''exact_js_ibex_compile::BundleInput::admit(source,range.clone(),bindings)?;
            return Ok(Self {source,bounds:[range.start as u32,range.end as u32]});''',
        'compile_module':'return exact_js_ibex_compile::compile_module(name,source);',
        'compile_module_graph':'return exact_js_ibex_compile::compile_module_graph(entry,modules);',
        'compile_bundle':'''let original=exact_js_ibex_compile::BundleInput::admit(input.source,
            input.bounds[0] as usize..input.bounds[1] as usize,&[])?;
            return exact_js_ibex_compile::compile_bundle(name,&original,range);''',
    }
    assert sorted(entries)==sorted(early)
    for name in names:
        at=code.index('{',code.index('pub fn '+name+'('))+1
        code=code[:at]+f'''
    eprintln!("called {name}");
    if std::env::var("SKIP_JIC").as_deref()==Ok("{name}"){{return Ok(0);}}
'''+code[at:]
    (work/'controls.rs').write_text(code)
    os.environ['JIC_ABI']=str(work/'controls.rs')
    probe=work/'probe.rs'
    for entry in [None]+entries:
        body=adapter
        if entry:
            at=body.index('{',body.index('pub fn '+entry+'('))+1
            body=body[:at]+early[entry]+body[at:]
        probe.write_text(body+'\n'+Path('oracle/probe.rs').read_text())
        compile_program('probe',probe,'-L','native=.','-A','unreachable_code')
        output=subprocess.check_output(['./probe'],cwd=work,stderr=subprocess.STDOUT,text=True)
        seen=set(re.findall(r'called (jic_\w+)',output))
        if entry:
            assert 'jic_'+entry not in seen and seen!=set(names),entry
            continue
        assert seen==set(names)
        for name in names:
            result=subprocess.run(['./probe'],env=dict(os.environ,SKIP_JIC=name),
                                  cwd=work,stderr=subprocess.PIPE,text=True)
            assert result.returncode==101 and 'panicked' in result.stderr,name
    os.environ['JIC_ABI']=str(abi)
    return dict(adapter_entries=len(entries),refused=len(entries),rust_substitutions=entries,skipped_calls=names)
