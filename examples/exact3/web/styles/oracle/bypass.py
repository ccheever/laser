"""Inject early returns only in sibling adapters compiled by the oracle."""
from pathlib import Path as P
import re
from integration import install_styles, link

faults={
    'html_css':'Cow::Borrowed("")','payload':'Ok(None)','stylesheet':'String::new()',
    'disposition':'Disposition::Behaviour("")','css_name':'""','unsupported':'String::new()',
    'iter':'[].iter()','into_iter':'[].iter()','pattern_length':'false','part':'None',
    'mark':'None','css':'String::new()','local_insets':'()','reads_local_inset':'0',
    'root_value':'true','paired_shadow':'true','paired_value':'true',
    'font_faces':'Err(String::new())','control_paint':'Err((0,String::new()))',
    'value':'Ok(String::new())','declaration':'Ok(String::new())',
    'node_styles':'(String::new(),String::new())'
}

def probes(work,tree,run):
    link(work,tree,run)
    src=tree/'web/src'
    targets=set()
    def inject(m):
        name=m[1]
        targets.add(name)
        return m[0]+'\nif super::probe_bypass::skip("'+name+'"){return '+faults[name]+';}\n'
    for name,code in [('styles',install_styles()),('options',P('oracle/adapter/option_color.rs').read_text()),
                      ('frames',P('oracle/adapter/keyframes.rs').read_text()),('bypass',P('oracle/bypass.rs').read_text())]:
        if name!='bypass':
            code=re.sub(r'(?m)^ *(?:pub(?:\(crate\))? fn |fn (?=into_iter))([a-z_]+)\b[^{]*\{',inject,code)
        path=src/('probe_'+name+'.rs')
        path.write_text(code)
        with (src/'projection.rs').open('a') as f:
            f.write('\n#[cfg(test)] #[path="'+path.name+'"] mod '+path.stem+';\n')
    assert set(faults)==targets,targets^set(faults)
    (work/'refused.txt').unlink(missing_ok=True)

def dials(work,tree):
    src=tree/'web/src'
    data=(tree/'web/tests/inherited_dials.rs').read_text()
    data=data.replace('    let map = map.unwrap();','''    let map = map.unwrap();
    observe_dials(&plan, |site| map.node(site).map_or(0,|m|m.1.0.line as usize));''')
    data=data.replace('    assert!(!authored_declarations(&ignored_value));','''    observe_dials(&ignored_value, |_| 0);
    assert!(!authored_declarations(&ignored_value));''')
    (src/'probe_dials.rs').write_text(data+'\n'+P('oracle/dials.rs').read_text())
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod probe_dials;\n')
    (work/'dials.jsonl').unlink(missing_ok=True)
