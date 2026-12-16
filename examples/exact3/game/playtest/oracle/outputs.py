"""Perturb successful K outputs in the scratch binding and check the consumer."""
from cases import required

def instrument(code):
    # Intervene after the ABI status check. Some calls return only through
    # a lent slice. In particular leave quote's length and status untouched.
    changes = {
        "pt_quote": "dst[0] = b'!';",
        "pt_plan_channels": "out_ret.events ^= 1;",
        "pt_check_nodes": "out_ret.status = 2;",
        "pt_unhex": "out_ret = -2;",
        "pt_sync": "out_ret = 0;",
        "pt_wire": "dst[0] ^= 1;",
        # Shorten the first record. Increasing the initial size can be
        # invisible because Vec::truncate ignores lengths above capacity.
        "pt_enqueue": "out_ret -= 1;",
        "pt_session": "state[0] ^= 1;",
        "pt_children": "dst.fill(0);",
        "pt_line": "saved[0] ^= 1;",
        "pt_io": "out_ret = 4;",
        "pt_advance": "out_ret = 2;",
        "pt_batch_turn": "out_ret = 4;",
        "idp_index": "index.fill(0);",
        "idp_rasterize_geometry_id": "rgba.fill(0);",
        "idp_size": "out_ret.status = 1;",
        "gr_search": "out_ret.request = 970;",
        "gr_answer": "out_ret.request = 970;",
    }
    # Select a populated result, e.g. the fill call after the array sizing
    # query or the actual provider request after its state initialization.
    when={"pt_drain":"out_ret > 0", "pt_contacts":"out_ret > 0", "pt_children":"!dst.is_empty()", "pt_sync":"op == 2 && out_ret != 0",
          "pt_identity_changed":"out_ret", "pt_unhex":"out_ret >= 0"}
    for name in sorted(required()):
        pos=code.index(f'pub fn {name}(')
        end=code.index('\n}',pos)
        at=code.index('    Ok(out_ret)',pos,end)
        change=changes.get(name,"out_ret = !out_ret;" if "Result<bool," in code[pos:at] else "out_ret ^= 1;")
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
    if 'test result: FAILED' in result:
        return 'test failure'
    assert 'test result: ok. 1 passed' in result, (fn,result[-400:])
    expected=work/'cases-stock'/trace.name
    if (trace/trace.name).read_bytes()!=expected.read_bytes():
        return 'different trace'
    return None

def require_outputs(expected,rejected):
    missing=expected-rejected.keys()
    if missing:
        raise AssertionError('unused K outputs: '+', '.join(sorted(missing)))

def check_outputs(run,work,copy,env,binaries):
    calls={}
    for line in (work/'mixed.extra.calls').read_text().splitlines():
        case,fn=line.split()
        calls.setdefault(fn,set()).add(case)
    require=required()
    assert require<=calls.keys(), require-calls.keys()
    rejected={}
    for fn in sorted(require):
        for case in sorted(calls[fn]):
            reason=try_output(run,work,copy,env,binaries[case],case,fn,'alter')
            if reason:
                rejected[fn]=dict(case=case,reason=reason)
                break
    require_outputs(require,rejected)
    return rejected
