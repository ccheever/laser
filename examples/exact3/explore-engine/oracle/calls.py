"""Observe successful returns from the generated FFI in the actual Cargo suites."""
from pathlib import Path
import re

# Entry points exercised by the unmodified tests. The library has additional
# exports used only by the direct replay (e.g. invalid configuration inputs).
REQUIRED = set('''
ee_policy ee_prepare ee_source_span ee_config ee_decode_schedule ee_replay_row ee_schedule_span ee_schedules
ee_mount ee_controls ee_metrics ee_subject
ee_action ee_display ee_node ee_delivery_request ee_write_effect ee_initial_slots ee_state ee_content
ee_gate ee_dispatch ee_publish ee_commit ee_history ee_queue ee_store ee_project ee_apply_turn model_session
ee_reference_gate ee_expect_new ee_expect ee_sides ee_effect ee_channels ee_finish_step ee_reference_reason
ee_config_field ee_pending ee_bind ee_capability ee_press ee_revision ee_reply ee_timer ee_reason
'''.split())

def instrument(work):
    original=(work/'ee.rs').read_text()
    pattern=r'(?m)^    let st = unsafe \{ laser_((?:ee_|model_)\w+)\(.*\n    LaserError::from_status\(st\)\?;'
    found=set()
    def mark(m):
        name=m[1]
        found.add(name)
        # A successful return, not the existence of a linked symbol, counts.
        return m[0]+f'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| eprintln!("EE_K_RETURN {name}"));'''
    traced=re.sub(pattern,mark,original)
    assert REQUIRED<=found,sorted(REQUIRED-found)
    out=work/'observed.rs'
    out.write_text(traced)
    return out

def observed(log):
    return set(re.findall(r'^EE_K_RETURN (\w+)$',Path(log).read_text(),re.M))

def require(names):
    missing=REQUIRED-names
    if missing:
        raise ValueError('missing successful K calls: '+', '.join(sorted(missing)))

def rejected(names):
    try:
        require(names)
    except ValueError:
        return True
    return False

def audit(work):
    cargo=observed(work/'adapter.log')
    public=observed(work/'public.log')
    require_public={'ee_policy','ee_policy_text','ee_replay_row','ee_source_span','ee_schedule_span','ee_decode_schedule'}
    assert require_public<=public,sorted(require_public-public)
    assert REQUIRED-{'ee_policy'}<=cargo,sorted(REQUIRED-{'ee_policy'}-cargo)
    real=cargo|public
    stock=observed(work/'reference.log')
    # Fault 1b uses all original bodies, with the same inputs and outputs.
    # Use the actual stock Cargo log as the substituted adapter result.
    assert not stock and rejected(stock)
    require(real)
    missing=[name for name in sorted(REQUIRED) if rejected(real-{name})]
    assert len(missing)==len(REQUIRED)
    return dict(returns=sorted(real),cargo=sorted(cargo),public=sorted(public),rust_only_rejected=True,omissions_rejected=missing)
