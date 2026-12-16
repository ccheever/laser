"""Prove every K call used by the arrival overlay has a runtime witness."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys


# Apply only at arrival's call sites. A failure in another group that
# happens to use the same shared entry cannot count as our witness.
replacements = {
    'rc_arrival_payload': 'answer=false;',
    'rc_arrival_changes': 'answer.count=1;',
    'rc_shelf_find': 'answer.old=0;',
    'rc_shelf_walk': 'answer=false;',
    'rc_shelf_slots': 'answer=0;',
    'rc_shelf_request': 'answer.id=0;',
    'rc_shelf_resume': 'answer.code=12;',
    'rc_records_wait_for_ready': 'answer.code=12;',
    'rc_renderer_pending_scopes': 'answer=0;',
    'rc_wait_action': 'answer=1;',
    'rc_wait_matches': 'answer=!answer;',
    'rc_wait_drain': 'answer=0;',
    'rc_arrival_snapshot': 'answer.owner=u32::MAX;',
    'rc_asset_capacity': 'answer.vertices=1u64<<32;',
    'rc_asset_stride': 'answer=false;',
    'rc_asset_publish': 'answer=false;',
    'rc_index_new': 'answer.limit=0;',
    'rc_index_need': 'answer=u64::MAX;',
    'rc_sized': 'answer=!answer;',
    'rc_vertices_range': 'answer=1u64<<32;',
    'rc_token_owner': 'answer=1;',
    'rc_registration_set': 'answer=false;',
    'rc_hook_install': 'answer=false;',
    'rc_hook_pending': 'answer=false;',
}


def instrument(work,tree):
    path=tree/'game/render-core/src/arrival.rs'
    binding=(work/'joined-abi/joined.rs').read_text()
    src=path.read_text()
    entries=set(re.findall(r'::(rc_\w+)\(',src))
    assert entries==replacements.keys(),entries^replacements.keys()
    src=re.sub(r'(?:crate::rc_native|k)::(rc_\w+)\(',r'arrival_probe::\1(',src)
    src+='\n#[allow(unused_mut)]\nmod arrival_probe {\nuse crate::rc_native::*;\n'
    for name,corrupt in replacements.items():
        signature=re.search(r'^pub fn '+name+r'\((.*?)\) -> Result<.*?\{',binding,re.M)
        args=','.join(part.split(':')[0] for part in signature[1].split(',') if part)
        src+=signature[0]+f"""
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    let mode=*MODE.get_or_init(||match std::env::var("RC_CHECK_CALL").as_deref(){{
        Ok("trace")=>1,Ok("{name}")=>2,Ok("replace_{name}")=>3,_=>0
    }});
    if mode==2 {{
        eprintln!("BYPASSED {name}");
        return Err(LaserError::Fail(0x5243));
    }}
    let mut answer=crate::rc_native::{name}({args})?;
    if mode==3 {{ eprintln!("REPLACED {name}"); {corrupt} }}
    if mode==1 {{
        std::thread_local!(static SEEN:std::cell::Cell<bool>=const{{std::cell::Cell::new(false)}});
        if !SEEN.replace(true){{eprintln!("ENTERED {name}");}}
    }}
    Ok(answer)
}}
"""
    path.write_text(src+'}\n')


def check(work):
    src=work/'overlay/game/render-core'
    entries=set(re.findall(r'::(rc_\w+)\(', (src/'src/arrival.rs').read_text()))
    assert entries
    log=(work/'adapter.log').read_text()
    cases={'bypasses':{},'replacements':{}}
    for kind,filters in [('unittests src/lib.rs',['arrival::tests::']),
                         ('tests/suite.rs',['shelf_waits::','shelf_ready::','asset_geometry::'])]:
        binaries=[exe for exe in re.findall('Running '+re.escape(kind)+r' \((.*)\)',log)
                  if Path(exe).name.startswith(('exact_game_render_core-','suite-'))]
        assert len(binaries)==1
        def probe(mode,args):
            p=subprocess.run([binaries[0],*args,'--test-threads=1','--show-output'],cwd=src,
                             text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                             env=dict(os.environ,RC_CHECK_CALL=mode))
            (work/('call-'+mode+'-'+Path(kind).stem+'.log')).write_text(p.stdout)
            return p.returncode,p.stdout
        rc,normal=probe('trace',filters)
        assert not rc,normal[-1200:]
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',normal,re.M|re.S):
            if 'test '+case+' ... ok' not in normal:
                continue
            for name in sorted(set(re.findall(r'ENTERED (rc_\w+)',body))&entries):
                for fault_kind,prefix,marker in [('bypasses','','BYPASSED '),('replacements','replace_','REPLACED ')]:
                    if name in cases[fault_kind]:
                        continue
                    rc,fault=probe(prefix+name,['--exact',case])
                    if rc and marker+name in fault and 'test '+case+' ... FAILED' in fault:
                        cases[fault_kind][name]=case
    for kind,hits in cases.items():
        print('Refused',kind,len(hits),'of',len(entries),flush=True)
        assert entries==hits.keys(),sorted(entries-hits.keys())
    (work/'calls.json').write_text(json.dumps(cases,indent=2)+'\n')
    return cases


if __name__=='__main__':
    check(Path(sys.argv[1]))
