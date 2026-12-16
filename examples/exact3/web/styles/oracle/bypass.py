"""Inject faults only in disposable copies compiled by the oracle."""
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
        if name=='styles':
            end='    (facts, text)'
            assert code.count(end)==1
            code=code.replace(end,'    facts[0] ^= super::probe_bypass::mask_fault();\n'+end)
        if name!='bypass':
            code=re.sub(r'(?m)^ *(?:pub(?:\(crate\))? fn |fn (?=into_iter))([a-z_]+)\b[^{]*\{',inject,code)
        path=src/('probe_'+name+'.rs')
        path.write_text(code)
        with (src/'projection.rs').open('a') as f:
            f.write('\n#[cfg(test)] #[path="'+path.name+'"] pub(crate) mod '+path.stem+';\n')
    assert set(faults)==targets,targets^set(faults)
    # Record calls back into runtime Rust bodies during adapted evaluations.
    # The stock comparator and the integration suite never set this guard.
    guarded=set()
    def trace(m):
        if m[1] not in targets: return m[0]
        guarded.add(m[1])
        return m[0]+'\n#[cfg(test)] crate::projection::probe_bypass::stock("'+m[1]+'");\n'
    for name in ['styles','keyframes','option_color']:
        path=src/(name+'.rs')
        path.write_text(re.sub(r'(?m)^ *(?:pub(?:\(crate\))? fn )([a-z_]+)\b[^{]*\{',trace,path.read_text()))
    assert guarded==targets-{'css_name','disposition','iter','into_iter'},guarded
    for name in ('refused.txt','scale.json'):
        (work/name).unlink(missing_ok=True)

def discard(work,tree,run):
    # Reproduce the reviewer's exact edit, including the still-live K call.
    path=tree/'web/src/probe_styles.rs'
    code=path.read_text()
    original='reads(StyleId::Width, css).0[0]'
    assert code.count(original)==1
    try:
        path.write_text(code.replace(original,'let _ = reads(StyleId::Width, css); super::styles::reads_local_inset(css)'))
        log=run('cargo','test','--offline','--locked','-p','exact-static-web','--lib',
                'harvest_styles_vectors_bypass',cwd=tree,reject=True)
        assert 'discarded K mask' in log and 'harvest_styles_vectors_bypass ... FAILED' in log, log[-1200:]
    finally:
        path.write_text(code)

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
