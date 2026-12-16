"""Exercise one binding at a time after its successful ABI call."""
import json
import os
import re
import subprocess

# A command from the wrong branch, a changed output word, or a flipped byte.
# Err from the ABI is never a successful wrong-answer control.
CHANGES = {
    'base_validate':'return Ok(out_ret ^ 1);',
    'med_admission':'return Ok(!out_ret);',
    'med_bridge':'return Ok(1);',
    'med_capture':'return Ok(1);',
    'med_take':'return Ok(0);',
    'med_file':'return Ok(6);',
    'med_filename':'if !dst.is_empty() { dst[0] = 0; }',
    'med_host':'s[0] = u64::MAX;',
    'med_offer':'return Ok(1);',
    'med_request':'return Ok(8);',
    'med_scenario':'return Ok(4);',
    'si_grant_part':'state.found = 0; return Ok(false);',
    'si_login':'return Ok(2);',
    'si_door':'return Ok(!out_ret);',
    'si_host':'return Ok(7);',
    'si_next':'return Ok(6);',
    'si_store':'return Ok(7);',
    'si_scenario':'return Ok(3);',
    'si_verify_assertion_nonce':'return Ok(4);',
    'dev_batch':'return Ok(0);',
    'dev_battery':'return Ok(0.0);',
    'dev_event':'published[0] = 0; published[1] = 0;',
    'dev_finish':'return Ok(1);',
    'dev_logical_cpus':'return Ok(0);',
    'dev_tick':'return Ok(false);',
    'dev_shift':'if !clear { return Ok(out_ret ^ 1); }',
    'dev_request':'return Ok(6);',
    'dev_script':'return Ok(5);',
    'dev_wakes':'return Ok(0);',
    'ph_call':'return Ok(8);',
    'ph_cleanup':'return Ok(5);',
    'ph_default':'policy[0] = 0; policy[1] = 0; policy[2] = 0;',
    'ph_forward':'return Ok(!out_ret);',
    'ph_requests':'return Ok(2);',
    'ph_mime':'return Ok(4u64 << 32);',
    'ph_next':'return Ok(7);',
    'ph_operation':'return Ok(4);',
    'ph_publish':'return Ok(false);',
    'ph_queue':'return Ok(0);',
    'ph_result':'return Ok(out_ret ^ 1);',
    'ph_stage':'if op == 1 { return Ok(2); }',
    'ph_scan':'state.kind = 0; state.used = 0; return Ok(0);',
    'ph_wakes':'return Ok(0);',
}


def inject(bindings, entries):
    def edit(m):
        name = m[1]
        if name not in entries:
            return m[0]
        change = CHANGES.get(name)
        if not change:
            assert 'dst: &mut [u8]' in m[0], name
            change = 'if !dst.is_empty() { dst[0] ^= 0x80; }'
        branch = '''
    if std::env::var_os("EXACT_TEST_WRONG_K").as_deref() == Some(std::ffi::OsStr::new("NAME")) {
        eprintln!("changed K output NAME");
        CHANGE
    }
'''.replace('NAME', name).replace('CHANGE', change)
        assert '    Ok(out_ret)' in m[0], name
        if name=='si_store':
            branch+="""
    if std::env::var_os("EXACT_TEST_WRONG_K").as_deref() == Some(std::ffi::OsStr::new("si_store_miss")) {
        return Ok(0);
    }
"""
        return m[0].replace('    Ok(out_ret)',branch+'    Ok(out_ret)')
    out = re.sub(r'^pub fn (\w+)\(.*?^\}', edit, bindings, flags=re.M|re.S)
    assert out.count('changed K output ') == len(entries)
    return out


def executable(cargo):
    log = cargo('test','--lib','--no-run','--message-format=json')
    artifacts = [json.loads(l) for l in log.splitlines() if l.startswith('{')]
    binary, = [a['executable'] for a in artifacts if a.get('executable') and a['profile']['test']]
    return binary


def check(binary, crate, entries, env):
    refused = {}
    for entry in sorted(entries):
        run = subprocess.run([binary,'--test-threads=1'],env=dict(env, EXACT_TEST_WRONG_K=entry),
                             cwd=crate,text=True,capture_output=True,timeout=300)
        failed = re.findall(r'^test (tests::\S+) \.\.\. FAILED$',run.stdout,re.M)
        if (run.returncode == 101 and failed and 'test result: FAILED' in run.stdout
                and 'changed K output '+entry in run.stdout):
            refused[entry] = failed
        else:
            print('accepted wrong answer',entry,run.returncode,run.stdout[-400:],run.stderr[-150:],flush=True)
    return refused
