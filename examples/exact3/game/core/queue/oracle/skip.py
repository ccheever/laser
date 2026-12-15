"""Test early returns and actual K results independently in the scratch adapter."""
import re

# The neutral result for an unexecuted operation. Tests must observe a
# different public result from the unmodified crate for each omission.
returns = {
    'new':'Self { trace, guard: k::GcQueueGuard { detached:true, ..Default::default() }, parked: Rc::default() }',
    'input':'Ok(())', 'install_input':'Ok(())', 'trace_input':'()',
    'set_args':'()', 'send':'Ok(())', 'is_paused':'true',
    'inject_input_fault':'()', 'record_inputs':'InputRecording::new(self.trace.clone())',
    'install_lease':'Ok(InputRecording::new(self.trace.clone()))',
    'input_cursor':'0', 'input_log_usage':'(0,0)', 'inputs_queued':'Ok(Vec::new())',
    'release_inputs':'()', 'is_attached':'false', 'detach':'()', 'attach':'()',
    'drop':'()', 'check_capsule_inputs':'Ok(())',
    'record_capsule_inputs':'Ok(InputRecording::new(self.trace.clone()))',
}

# Change an actual return or edit after the native function reports
# success. The method probes run in separate processes, one fault each.
changes = {
    'new': ('gc_queue_new_guard', 'out_ret.detached = true'),
    'input': ('gc_queue_request', 'out_ret = 1'),
    'install_input': ('gc_queue_effects', 'out_ret.trace = false'),
    'trace_input': ('gc_queue_trace', 'log[0] ^= 2'),
    'set_args': ('gc_queue_stamp', 'out_ret.at ^= 1'),
    'send': ('gc_queue_stamp', 'out_ret.at ^= 1'),
    'is_paused': ('gc_sim_is_paused', 'out_ret ^= 1'),
    'inject_input_fault': ('gc_sim_inject_input_fault', 'out_ret = 2'),
    'record_inputs': ('gc_queue_begin', 'live.active = false'),
    'install_lease': ('gc_queue_begin', 'live.active = false'),
    'input_cursor': ('gc_sim_input_cursor', 'out_ret ^= 2'),
    'input_log_usage': ('gc_queue_pinned_charge', 'out_ret ^= 1'),
    'inputs_queued': ('gc_queue_page', 'out_ret.tick ^= 1'),
    'release_inputs': ('gc_sim_release_inputs', 'out_ret.length = 1'),
    'is_attached': ('gc_input_recording_is_attached', 'out_ret = !out_ret'),
    'detach': ('gc_queue_park', 'out_ret = 0'),
    'attach': ('gc_queue_resume', 'out_ret = 0'),
    'drop': ('gc_queue_stop', 'out_ret = 0'),
    'check_capsule_inputs': ('gc_queue_capsule_topic', 'out_ret = 0'),
    'record_capsule_inputs': ('gc_queue_begin', 'live.capsule = false'),
}
assert changes.keys() == returns.keys()


def bindings(src):
    for entry, (name, change) in changes.items():
        start = src.index('pub fn ' + name + '(')
        end = src.index('\n}', start)
        at = src.index('    Ok(out_ret)', start, end)
        assert f'laser_{name}(' in src[start:at] and 'LaserError::from_status(st)?' in src[start:at]
        src = src[:at] + f'    if super::twist("{entry}", "{name}") {{ {change}; }}\n' + src[at:]
    return src


def instrument(src):
    for name,value in returns.items():
        pattern = rf'(?m)^    (?:pub(?:\(super\))? )?fn {name}\b[^{{]*\{{'
        hits=list(re.finditer(pattern,src))
        if hits:
            assert len(hits)==1
            at=hits[0].end()
            src=src[:at]+f'''
        #[cfg(debug_assertions)]
        let _scope = crate::queue::enter("{name}");
        #[cfg(debug_assertions)]
        if crate::queue::skip("{name}") {{ return {value}; }}'''+src[at:]
    return src

if __name__ == '__main__':
    import os
    import subprocess
    wide=subprocess.check_output(['./original','wide'])
    assert wide==subprocess.check_output(['./integrated','wide'])
    print("Matching wide admission",wide.decode().strip())
    diagnostics=subprocess.check_output(['./original','diagnostics'])
    assert diagnostics==subprocess.check_output(['./integrated','diagnostics'])
    print("Matching diagnostics", len(diagnostics.splitlines()))
    for name in returns:
        reference=subprocess.check_output(['./original', name])
        actual=subprocess.check_output(['./integrated', name])
        assert actual==reference, (name,reference,actual)
        changed=subprocess.run(['./integrated', name], capture_output=True,
                               env=dict(os.environ,GC_QUEUE_SKIP=name),check=True)
        assert f'bypassed {name}\n'.encode() in changed.stderr, name
        assert changed.stdout!=reference, (name,reference,changed.stdout)
        print('Rejected bypass', name)

        binding = changes[name][0]
        changed = subprocess.run(['./integrated', name], capture_output=True,
                                 env=dict(os.environ, GC_QUEUE_TWIST=name), check=True)
        assert f'changed {name} {binding}\n'.encode() in changed.stderr, (name, binding, 'missing K call')
        assert changed.stdout != reference, (name, binding, 'unused K result')
        print('Rejected changed result', name, binding)
