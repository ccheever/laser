"""Per-run evidence of successful native calls inside each public entry."""
import os, re, tempfile
from pathlib import Path

# The two forwarding pairs each share a binding. Measure their scopes separately.
entries={'surface':{'arguments':0,'keys':1,'shape':2,'newer_rust':3,'newer_rust_than':3},
         'publication':{'publish_plan':4,'publish_plan_output':4},'reach':{'from_manifest':5}}
all_entries=set().union(*entries.values())

def traced(root,work):
    source=(work/'abi/publisher.rs').read_text()
    for name,op in [('surface_read','if state!=0 { super::completed(keys as usize); }'),
                    ('surface_plan','super::completed(2);'),('surface_scan','super::completed(3);'),
                    ('reach_next','super::completed(5);')]:
        start=source.index('pub fn cli_'+name+'(')
        end=source.index('\n}',start)
        check='LaserError::from_status(st)?;'
        assert source[start:end].count(check)==1 and 'unsafe { laser_cli_'+name+'(' in source[start:end]
        source=source[:start]+source[start:end].replace(check,check+'\n    '+op)+source[end:]
    seam=(work/'seam_abi/publish_seams.rs').read_text()
    names=re.findall(r'(?m)^pub fn (cli_\w+)\(',seam)
    assert names
    for name in names:
        start=seam.index('pub fn '+name+'(')
        point=seam.index('{',start)+1
        guard=f'\n    if std::env::var("PUBLISH_SEAM_FAULT").as_deref()==Ok("omit_{name}") {{words.fill(0);return Ok(0)}}'
        seam=seam[:point]+guard+seam[point:]
        point=seam.index('    Ok(out_ret)',point)
        guard=f'    if std::env::var("PUBLISH_SEAM_FAULT").as_deref()==Ok("id_{name}") {{words[1]^=1;}}\n'
        if name=='cli_surface_declarations':
            guard=guard.replace('words[1]^=1;', 'if out_ret==4 { words[1]^=1; }')
        if name in ('cli_reach_source','cli_reach_resolve'):
            guard=guard.replace('words[1]^=1;', 'words[0]^=1;')
        seam=seam[:point]+guard+seam[point:]
    (work/'seam_controls.rs').write_text(seam)
    source+='\n#[path="seam_controls.rs"] mod seams;\npub use seams::{'+','.join(names)+'};\n'
    store=(work/'store_abi/publish_store.rs').read_text()
    store_names=re.findall(r'(?m)^pub fn (cli_store_\w+)\(',store)
    changes={'cli_store_step':'words[4]^=1;', 'cli_store_artifact':'words[0]^=2;',
             'cli_store_slot':'if action==1 && out_ret==1 {words[0]^=1;}'}
    assert set(store_names)==set(changes)
    for name in store_names:
        start=store.index('pub fn '+name+'(')
        point=store.index('{',start)+1
        guard=f'\n    if std::env::var("PUBLISH_SEAM_FAULT").as_deref()==Ok("omit_{name}") {{return Ok(0)}}'
        store=store[:point]+guard+store[point:]
        point=store.index('    Ok(out_ret)',point)
        guard=f'    if std::env::var("PUBLISH_SEAM_FAULT").as_deref()==Ok("id_{name}") {{ {changes[name]} }}\n'
        if name=='cli_store_step':
            guard+='    if out_ret==4 {super::super::completed(4);}\n'
        store=store[:point]+guard+store[point:]
    (work/'store_controls.rs').write_text(store)
    source+='\n#[path="store_controls.rs"] mod store;\npub use store::{'+','.join(store_names)+'};\n'
    edit=(work/'edit_abi/plan_edit.rs').read_text()
    point=edit.index('{',edit.index('pub fn cli_reach_edit('))+1
    edit=edit[:point]+'''
    if std::env::var("PUBLISH_SEAM_FAULT").as_deref()==Ok("omit_cli_reach_edit") {return Ok(0)}
    '''+edit[point:]
    point=edit.index('    Ok(out_ret)',point)
    edit=edit[:point]+'''
    if std::env::var("PUBLISH_SEAM_FAULT").as_deref()==Ok("id_cli_reach_edit") {dst[0]^=1;}
    '''+edit[point:]
    (work/'edit_controls.rs').write_text(edit)
    source+='\n#[path="edit_controls.rs"] mod edits;\npub use edits::cli_reach_edit;\n'
    (work/'traced.rs').write_text(source+(root/'oracle/adapter/trace.rs').read_text())

def instrument(module,source):
    for name,i in entries[module].items():
        m=re.search(r'\bfn '+name+r'[<(][^{]*\{',source)
        assert m,name
        end=source.index('\n}',m.end())
        body=source[m.end():end]
        source=(source[:m.end()]+f'\n    let _proof=cli_k::observe({i},"{name}");'
                +'\n    let answer=(||{'+body+'\n    })();\n    _proof.answered(answer)'+source[end:])
    return source

def start(work):
    path=Path(tempfile.mkdtemp(prefix='entries-',dir=work))
    os.environ['PUBLISH_TRACE']=str(path)
    return path

def finish(path,record,required):
    os.environ.pop('PUBLISH_TRACE')
    names={f.name for f in path.iterdir()}
    record['k_entries']=sorted(names & all_entries)
    record['missed_entries']=sorted(names-all_entries)
    record['absent_entries']=sorted(required-names)
    print(record['name'],'K calls',record['k_entries'],'misses',record['missed_entries'],flush=True)
    return not record['missed_entries'] and not record['absent_entries']
