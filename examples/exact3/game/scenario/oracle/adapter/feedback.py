"""Compare the public Debug and rollback outputs in stock and integrated binaries."""
import hashlib, json
from pathlib import Path
from adapter.bypass import rejected, require_entries

def compare_feedback(s,dest,run,env,ev):
    example=dest/'examples/sc_feedback.rs'
    example.write_bytes(Path('oracle/feedback_probe.rs').read_bytes())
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
        entries=set(trace.read_text().splitlines())
        require_entries({'sc_feedback_debug','sc_insert','sc_record','sc_cause','sc_feedback','sc_plan'},entries)
        for name in sorted(entries):
            rejected(built,[],dest,env,name)
        ev['skip_k']['feedback']=sorted(entries)
        ev['feedback_probe']=dict(output=observed,sha256=hashlib.sha256(observed.encode()).hexdigest())
        print('Matched feedback Debug, report and rollback, refused',len(entries),'bypasses',flush=True)
    finally:
        example.unlink()
