"""Perturb successful K outputs in the scratch binding and check the consumer."""
from cases import required
from pathlib import Path
import hashlib
import json
import shutil

def instrument(code):
    # Every mutable loan uses its actual payload, or a semantic result
    # (a status, decision or request), never a damaged shape or length.
    changes = {
        "base_encode64": "dst[0] = b'Z';",
        "gr_answer": "out_ret.request = 970;",
        "gr_refusal": "dst[0] = b'!';",
        "gr_search": "out_ret.request = 970;",
        "gr_search_at": "out_ret = 1;",
        "idp_index": "index.fill(0);",
        "idp_pick": "out_ret = 7u64 << 32;",
        "idp_rasterize_geometry_id": "rgba.fill(0);",
        "idp_size": "out_ret.status = 1;",
        "idp_validate": "out_ret = 1;",
        "pt_accept_line": "out_ret = false;",
        "pt_actions": "dst.swap(0, 1);",
        "pt_admit": "out_ret = 0;",
        "pt_advance": "out_ret = 2;",
        "pt_bad": "dst[0] = b'!';",
        "pt_batch_open": "frame[3] = 0;",
        "pt_batch_turn": "out_ret = 20;",
        "pt_budget": "out_ret = false;",
        "pt_capsule": "out_ret = 2;",
        "pt_changed_command": "out_ret = false;",
        "pt_check_nodes": "dst[0] = b'!';",
        "pt_children": "dst[0] = dst[1];",
        "pt_compact64": "dst[0] = b'Z';",
        "pt_contacts": "dst[0].view = 77;",
        "pt_decode64": "dst[0] = b'!';",
        "pt_default_phase": "out_ret = 2;",
        "pt_destructive": "out_ret = false;",
        "pt_dispatch": "out_ret = 0;",
        "pt_drain": "rows[0].tick = 17;",
        "pt_drive": "pin[0] = 17;",
        "pt_elapsed": "out_ret = 17;",
        "pt_enqueue": "storage[16] = b'K';",
        "pt_envelope": "dst[0] = b'!';",
        "pt_filter": "dst.swap(0, 1);",
        "pt_filter_args": "dst[0] |= 2;",
        "pt_find": "out_ret = 0;",
        "pt_flick_detail": "dst[0] = b'!';",
        "pt_frames": "dst[0] = 17;",
        "pt_gesture": "dst[4] = 17;",
        "pt_held": "out_ret = 3;",
        "pt_id_detail": "dst[0] = b'!';",
        "pt_identity_changed": "out_ret = false;",
        "pt_inline": "dst[0] = 8;",
        "pt_input_detail": "dst[0] = b'!';",
        "pt_input_request": "dst[2] = 1;",
        "pt_io": "out_ret = 4;",
        "pt_lease": "out_ret = 3;",
        "pt_limit": "out_ret = false;",
        "pt_line": "saved[2] = b'x';",
        "pt_mask": "out_ret = 8;",
        "pt_message": "dst[0] = b'!';",
        "pt_name": "out_ret = 11u64 << 32;",
        "pt_names": "dst[0] += 1;",
        "pt_observe": "changes.swap(0, 1);",
        "pt_open": "info[1] = 17;",
        "pt_operands": "out_ret = 4;",
        "pt_owners": "dst[3] = 7f32.to_bits(); dst[7] = 19f32.to_bits();",
        "pt_parity": "out_ret = 2;",
        "pt_parse": "text[0] = b'x';",
        "pt_pick": "out_ret = false;",
        "pt_plan_channels": "out_ret.events = 0;",
        "pt_point_detail": "dst[0] = b'!';",
        "pt_pointer_commit": "dst[6] = 77;",
        "pt_predicate": "dst[1] = 1;",
        "pt_quote": "dst[0] = b'!';",
        "pt_read": "out_ret = false;",
        "pt_record": "out_ret = 4;",
        "pt_reload": "out_ret = 1;",
        "pt_render": "dst[0] = b'!';",
        "pt_replay": "out_ret = 0;",
        "pt_report": "dst[0] = b'!';",
        "pt_save": "dst[4] = b'S';",
        "pt_schedule": "dst[5] = 1;",
        "pt_session": "state[0] = 17;",
        "pt_submit": "dst[6] = b'K';",
        "pt_sync": "out_ret = 0;",
        "pt_target": "out_ret = 1;",
        "pt_timed": "out_ret = 0;",
        "pt_uint": "dst[0] = 1;",
        "pt_unhex": "dst[0] = 77;",
        "pt_wire": "dst[0] ^= 1;",
    }
    when = {
        "pt_contacts": "out_ret > 0 && tag == 3",
        "pt_drain": "out_ret > 0", "pt_actions": "out_ret >= 2",
        "pt_filter": "out_ret >= 2", "pt_observe": "out_ret >= 2",
        "pt_owners": "out_ret >= 10 && dst[2] & 1 == 1",
        "pt_batch_turn": "completed && !ok && out_ret & 255 == 4",
        "pt_children": "dst.len() >= 2", "pt_sync": "op == 2 && out_ret != 0",
        "pt_identity_changed": "out_ret", "pt_unhex": "out_ret > 0",
        "pt_uint": 'key == b"max_ticks"', "pt_name": "domain == 0",
        "pt_find": 'key == b"id" && out_ret != 0', "pt_held": "out_ret == 2",
        "pt_check_nodes": "out_ret.length > 0", "idp_pick": "!rows.is_empty()",
        "pt_frames": "out_ret", "pt_inline": "out_ret == 1",
        "pt_enqueue": "!name.is_empty()", "pt_line": "buf.len() >= 3",
        "pt_submit": "out_ret > 6", "pt_pointer_commit": "out_ret > 6",
        "pt_compact64": "out_ret > 0", "pt_decode64": "out_ret > 0",
        "base_encode64": "out_ret > 0", "pt_changed_command": "out_ret",
        "pt_destructive": "out_ret", "pt_names": "out_ret > 0",
    }
    assert changes.keys() == required() and when.keys() <= changes.keys()
    for name in sorted(required()):
        pos=code.index(f'pub fn {name}(')
        end=code.index('\n}',pos)
        at=code.index('    Ok(out_ret)',pos,end)
        change=changes[name]
        condition=when.get(name,"true")
        code=code[:at]+f'    if {condition} && crate::alter("{name}") {{ {change} }}\n'+code[at:]
    return code+'''
fn alter(entry: &str) -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    static CHANGED: AtomicBool = AtomicBool::new(false);
    if std::env::var("PT_ALTER").as_deref() != Ok(entry)
        || CHANGED.swap(true, Ordering::SeqCst) { return false; }
    std::fs::write(std::env::var_os("PT_CHANGED").unwrap(), entry).unwrap();
    true
}
'''

def executables(run, artifacts, copy, env):
    built=run('cargo','test','--offline','--locked','-p','exact-game-playtest',
              '--no-run','--message-format=json',cwd=copy,env=env)
    result={}
    for event in artifacts(built):
        binary=event.get('executable')
        if binary and event['profile']['test']:
            for line in run(binary,'--list',cwd=copy,env=env).splitlines():
                if line.endswith(': test'):
                    result[line[:-6]]=binary
    return result

def try_output(run,work,copy,env,binary,case,fn,group):
    trace=work/group/fn/case.replace('::','-')
    trace.mkdir(parents=True)
    marker=trace/'changed'
    result=run(binary,'--exact',case,cwd=copy/'playtest',
               env=dict(env,PT_ALTER=fn,PT_CHANGED=str(marker),
                        PT_TRACE=str(trace/'calls'),PT_CASES=str(trace)))
    if not marker.exists():
        assert 'test result: ok. 1 passed' in result, (fn,case)
        return None
    assert marker.read_text()==fn, (case,fn)
    assert 'test result: FAILED' not in result, result[-600:]
    assert 'test result: ok. 1 passed' in result, (fn,result[-400:])
    expected=work/'cases-stock'/trace.name
    if (trace/trace.name).read_bytes()!=expected.read_bytes():
        return 'different trace'
    return None

def require_outputs(expected,rejected):
    missing=expected-rejected.keys()
    if missing:
        raise AssertionError('unused K outputs: '+', '.join(sorted(missing)))

def seed_owners(src, game):
    """Keep unpack including its checks, then return the two original bodies."""
    path=src/'actionability.rs'
    code=path.read_text()
    for name,args in [('resolve_owner_actionability','snap,target'),
                      ('group_owner_actionability','snap,cap')]:
        start=code.index('{',code.index('pub(crate) fn '+name))+1
        end=code.index('\n}',start)
        call=code[start:end]
        code=code[:start]+f'''
    let _checked = (|| {{ {call} }})();
    seeded::{name}({args})'''+code[end:]
    path.write_text(code+'\nmod seeded;\n')
    path.with_suffix('').mkdir(exist_ok=True)
    shutil.copy(game/'playtest/src/actionability.rs',path.with_suffix('')/'seeded.rs')


def check_outputs(run,work,game,env,src,rust_args):
    """No adapter assertion, panic, length error or arbitrary delta can pass."""
    here=Path.cwd()
    from cases import check_sites
    effects=json.loads(Path('oracle/effects.json').read_text())
    assert set(effects)==required()|{'pt_owners.group'}
    args=rust_args()+['-L',f'dependency={work}','--extern',f'pt={work}/libpt.rlib']
    def build(root,label):
        check_sites(root)
        lib=work/('lib'+label+'.rlib')
        run(*args,'--crate-type=rlib','--crate-name=ported',root/'lib.rs','-o',lib,cwd=game)
        run(*args,'--extern',f'ported={lib}',here/'oracle/consumer.rs','-o',work/label,cwd=game)
        return work/label

    def observe(binary,key,mode):
        entry=key.split('.')[0]
        d=work/'consumers'/key/mode
        d.mkdir(parents=True)
        marker=d/'changed'
        local=dict(env,PT_TRACE=str(d/'calls'),PT_CHANGED=str(marker),PT_PROBE=mode)
        if mode!='normal':
            local['PT_ALTER']=entry
        if mode=='discard':
            local['PT_DISCARD']='1'
        result=run(binary,key,env=local)
        assert entry in {line.split()[-1] for line in (d/'calls').read_text().splitlines()},key
        if mode!='normal':
            assert marker.read_text()==entry,(key,mode)
        stock,mixed=map(json.loads,result.splitlines())
        before,expected=effects[key]
        assert stock==before and before!=expected,(key,mode,stock,before)
        if mode=='normal':
            assert mixed==stock,(key,mixed,stock)
        else:
            assert mixed in (stock,expected),(key,mode,mixed,expected)
            propagated={key:mixed} if mixed==expected else {}
            if mode=='alter':
                require_outputs({key},propagated)
            else:
                assert mixed==stock,(key,mode,mixed)
                try:
                    require_outputs({key},propagated)
                except AssertionError as exc:
                    return str(exc)
                raise AssertionError('stock bypass accepted: '+key)
        return hashlib.sha256(mixed.encode()).hexdigest()

    binary=build(src,'consumer')
    rejected={}
    for key in sorted(effects):
        item=dict(stock_sha256=observe(binary,key,'normal'),
                  altered_sha256=observe(binary,key,'alter'),
                  discard=observe(binary,key,'discard'))
        rejected.setdefault(key.split('.')[0],{})[key]=item
    require_outputs(required(),rejected)
    seed=work/'seed-owners'
    shutil.copytree(src,seed)
    seed_owners(seed,game)
    bypass=build(seed,'owner_control')
    for key in ('pt_owners','pt_owners.group'):
        rejected['pt_owners'][key]['stock_bodies']=observe(bypass,key,'owner_stock')
    print('public results',len(rejected),'entries',len(effects),'predictions',flush=True)
    return rejected
