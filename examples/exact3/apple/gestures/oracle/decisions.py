"""Observe the decision or state change each C entry requires on the trace."""
import os,re,subprocess

# Some calls end before producing a payload. These are the operations
# observable on the empty overlay, empty snapshot and drain fixtures.
def required(name):
    return {
        "register_dsl":"register_dsl registration",
        "step_pointer":"step_pointer plan_batch",
        "advance":"advance plan_batch",
        "detach_node":"detach_node motion_reply",
        "take_haptics":"drain_cues",
        "take_commits":"clear_commits",
        "reorder_sync_snapshot":"visit_plan",
        "reorder_lifted":"clock publish_loans",
        "reorder_cancel":"reorder_cancel motion_reply",
        "reorder_reject_hold":"reorder_reject_hold motion_reply",
    }.get(name,name).split()

def trace_bindings(code):
    # Only completed calls count. Instrument both the owner and the scalar ABI.
    seen=0
    def instrument(m):
        nonlocal seen
        fn=re.findall(r'pub fn (?:apple_gesture_|r#)(\w+)\(',code[:m.start()])
        if not fn: return m[0]
        seen+=1
        return m[0]+f' crate::completed("{fn[-1]}");'
    result=re.sub(r'^ *(?:LaserError::from_status\(st\)|status\((?:\(pair >> 32\) as u32|unsafe \{ method[0-9]+\(.*\) \})\))\?;',instrument,code,flags=re.M)
    assert seen>=code.count("pub fn r#")+code.count("pub fn apple_gesture_")
    return result

def decisions(binary,expected,names,replace=None):
    env=os.environ.copy()
    if replace: env['GESTURE_REPLACE']=replace
    p=subprocess.run([binary],capture_output=True,text=True,env=env,check=True)
    assert p.stdout==expected,(replace,p.stdout)
    seen={}
    for line in p.stderr.splitlines():
        if line.startswith("observed "):
            _,entry,*calls=line.split()
            seen.setdefault(entry,set()).update(calls)
    assert set(seen)==set(names),seen
    if replace: assert seen[replace]=={'handle'},(replace,seen)
    return {n:sorted(set(required(n))-seen[n]) for n in ([replace] if replace else names) if set(required(n))-seen[n]}

def replacements(run,cmd,root,names,expected,deps,quick,original,seeds):
    # A real K call completes in the selected original Rust body. Run
    # its entire trace against a stock session so void entries, callbacks
    # and pointer identity are tested with valid lifetimes too.
    pattern=r'pub (?:unsafe )?extern "C" fn exact_gesture_(\w+)\([^{}]*?\)\s*(?:->[^{}]+)?\{'
    assert sorted(re.findall(pattern,original))==sorted(names)
    def inject(m):
        return m[0]+f'\nif std::env::var("GESTURE_REPLACE").as_deref()==Ok("{m[1]}") {{ let _=crate::decoy::apple_gesture_handle(0).unwrap(); }}\n'
    (root/"gestures.rs").write_text(re.sub(pattern,inject,original)+seeds)
    binary=root/'replacement'
    run(*cmd,'--cfg','replacement','--extern',f'exact_motion={quick}/debug/libexact_motion.rlib',
        *['-Ldependency='+p for p in deps],'-Lnative='+str(root.parent),'-lstatic=gestures','-o',binary,
        env=dict(os.environ,GESTURE_BINDINGS=str(root/'bindings.rs')))
    refused={}
    for n in names:
        missing=decisions(binary,expected,names,n)
        assert n in missing,n
        refused[n]=missing[n]
    return dict(refused=len(refused),missing=refused)

# For calls exposing a scalar on this trace, change the successful
# decision at the generated ABI and observe it at the public C entry.
# Changing registration may also change subsequent observations.
changes={
    'register_dsl':'false','observe_style':'false','next_deadline':'42.0',
    'sample_transform':'!out_ret','handoff_bounds':'!out_ret',
    'reorder_step_pointer':'out_ret ^ 1','reorder_refresh':'0',
    'reorder_autoscroll':'!out_ret','reorder_sibling_offsets':'!out_ret',
    'reorder_available_actions':'out_ret ^ 1','plan_batch':'value ^ 1',
}

def inject_answers(code):
    for op,expr in changes.items():
        owner=op=='plan_batch'
        start=code.index('pub fn '+('r#' if owner else 'apple_gesture_')+op+'(')
        name='value' if owner else 'out_ret'
        pos=code.index('Ok('+name+')',start)
        assert 'pub fn ' not in code[start+7:pos]
        code=code[:pos]+f'if std::env::var("GESTURE_ANSWER").as_deref()==Ok("{op}") {{ {name}={expr}; }}\n    '+code[pos:]
    return code

def answer_checks(binary,expected):
    changed={}
    for op in changes:
        altered=subprocess.check_output([binary],text=True,stderr=subprocess.DEVNULL,
                                        env=dict(os.environ,GESTURE_ANSWER=op))
        for entry in (['step_pointer','advance'] if op=='plan_batch' else [op]):
            def row(output):
                match,=[s for s in output.splitlines() if s.startswith(entry+' ')]
                return match
            before,after=row(expected),row(altered)
            assert before!=after,(entry,before,after)
            changed[entry]=dict(stock=before,changed=after)
    return changed
