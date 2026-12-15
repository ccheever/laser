"""Inject one early return at a time in the debug-only scratch adapter."""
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

def instrument(src):
    for name,value in returns.items():
        pattern = rf'(?m)^    (?:pub(?:\(super\))? )?fn {name}\b[^{{]*\{{'
        hits=list(re.finditer(pattern,src))
        if hits:
            assert len(hits)==1
            at=hits[0].end()
            src=src[:at]+f'''
        #[cfg(debug_assertions)]
        if crate::queue::skip("{name}") {{ return {value}; }}'''+src[at:]
    return src

if __name__ == '__main__':
    import os
    import subprocess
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
