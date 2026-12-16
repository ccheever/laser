"""Observe successful returns from the generated FFI in the actual Cargo suites."""
from pathlib import Path
import re, controls

# Every entry the adapter calls, including provider helpers and error paths.
REQUIRED = set('''
ee_policy ee_prepare ee_source_span ee_config ee_decode_schedule ee_replay_row ee_schedule_span ee_schedules
ee_mount ee_controls ee_metrics ee_subject
ee_action ee_display ee_node ee_delivery_request ee_write_effect ee_initial_slots ee_state ee_content
ee_gate ee_dispatch ee_publish ee_commit ee_history ee_queue ee_store ee_project ee_apply_turn model_session
ee_reference_gate ee_expect_new ee_expect ee_sides ee_effect ee_channels ee_finish_step ee_reference_reason
ee_config_field ee_pending ee_bind ee_capability ee_press ee_revision ee_reply ee_timer ee_reason
ee_activity ee_cancelled ee_cannot_take ee_configure ee_dequeue ee_drop ee_end ee_fixture_error
ee_grow_queue ee_holds ee_live ee_locate ee_missing ee_mount_reason ee_policy_text ee_problem
ee_serial ee_settle ee_timer_name base_digits
'''.split())

def instrument(work):
    original=(work/'ee.rs').read_text()
    pattern=r'(?m)^    let st = unsafe \{ laser_((?:ee_|model_|base_)\w+)\(.*\n    LaserError::from_status\(st\)\?;'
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
    need=REQUIRED-{'ee_policy','ee_policy_text','ee_mount_reason','ee_fixture_error','base_digits'}
    assert need<=cargo,sorted(need-cargo)
    extra=observed(work/'controls.log')
    assert {'ee_cannot_take','ee_fixture_error','ee_mount_reason','base_digits'}<=extra
    real=cargo|public|extra
    stock=observed(work/'reference.log')
    # Fault 1b uses all original bodies, with the same inputs and outputs.
    # Use the actual stock Cargo log as the substituted adapter result.
    assert not stock and rejected(stock)
    require(real)
    missing=[name for name in sorted(REQUIRED) if rejected(real-{name})]
    assert len(missing)==len(REQUIRED)
    return dict(controls=sorted(extra),returns=sorted(real),cargo=sorted(cargo),public=sorted(public),rust_only_rejected=True,omissions_rejected=missing)
