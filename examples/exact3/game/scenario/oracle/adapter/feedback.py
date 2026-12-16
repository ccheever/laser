"""Compare the public Debug and rollback outputs in stock and integrated binaries."""
import hashlib, json, re
from pathlib import Path
from adapter.bypass import discard, rejected, require_entries

def compare_feedback(s,dest,run,env,ev):
    example=dest/'examples/sc_feedback.rs'
    probe=Path('oracle/feedback_probe.rs').read_text().replace('    check_runner();','    uncommon(); check_runner();')
    probe+='\nuse exact_game_core::{data,InputEvent}; use exact_game_scenario::{Drive,DriveInput,DrivePin};\n'
    for name in ['decode','sweep_message','shrink_message','uncommon']:
        probe+=(Path('oracle/adapter')/(name+'.rs')).read_text()
    example.write_text(probe)
    try:
        result=run('cargo','build','--offline','--locked','-p','exact-game-scenario',
                   '--example','sc_feedback','--message-format=json-render-diagnostics',cwd=dest,env=env)
        outputs=[json.loads(x) for x in result.splitlines() if x.startswith('{')]
        built,=[m['executable'] for m in outputs if m.get('target',{}).get('name')=='sc_feedback' and m.get('executable')]
        trace=s/'feedback-bindings'
        trace.unlink(missing_ok=True)
        expected=run(s/'stock-feedback')
        observed=run(built,cwd=dest,env=dict(env,SC_CLI_TRACE=str(trace)))
        assert expected==observed,(expected,observed)
        expected_geometry=run(s/'stock-feedback','geometry')
        actual_geometry=run(built,'geometry',cwd=dest)
        assert expected_geometry==actual_geometry,(expected_geometry[:500],actual_geometry[:500])
        ev['runner_probe']=dict(cases=len(re.findall(r'^\d+ [0-9a-f]{8} ',actual_geometry,re.M)),
                                sha256=hashlib.sha256(actual_geometry.encode()).hexdigest())
        entries=set(trace.read_text().splitlines())
        require_entries({'sc_decode_window','sc_shrink_error','sc_sweep_message','sc_keep_anchor','sc_keep_bytes','sc_binding','sc_feedback_debug','sc_insert','sc_record','sc_cause','sc_feedback','sc_plan'},entries)
        for name in sorted(entries):
            rejected(built,[],dest,env,name)
            if name not in ev["skip_k"]["tests"]: discard(built,[],dest,env,name)
        ev['skip_k']['feedback']=sorted(entries)
        ev['feedback_probe']=dict(output=observed,sha256=hashlib.sha256(observed.encode()).hexdigest())
        print('Matched feedback Debug, report and rollback, refused',len(entries),'bypasses',flush=True)
    finally:
        example.unlink()
