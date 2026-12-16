"""Compare the adapter with the original family function on parsed syntax."""
import os
from pathlib import Path
import shutil


def compare(work, overlay, run):
    trace = work / 'trace_family'
    if trace.exists():
        shutil.rmtree(trace)
    trace.mkdir()
    env = os.environ
    original = Path(env['RUST_TREE']) / 'contract/lower/src/components_frames.rs'
    file = overlay / 'contract/lower/src/components_frames.rs'
    current = file.read_text()
    source = original.read_text()
    body = source[source.index('pub(crate) fn bundled_family('):]
    reference = body.replace('fn bundled_family(', 'fn reference_family(', 1)
    cases = Path(__file__).resolve().parents[1] / 'family_differential.rs'
    cmd = ['cargo', 'test', '--offline', '--locked', '-p', 'contract-lower',
           '--lib', 'component_family_differential']
    before = env.get('CL_TRACE')
    try:
        env['CL_TRACE'] = str(trace)
        file.write_text(current + '\n#[cfg(test)]\n' + reference + '\n' + cases.read_text())
        output = run(cmd, 'family_comparison', overlay)
        assert 'test result: ok. 1 passed' in output
        reached = sorted(p.name for p in trace.iterdir())
        for name in ('named', 'measures', 'fonts'):
            assert 'cl_components_' + name in reached, name
        return dict(command=' '.join(cmd), passed=1, reached=reached)
    finally:
        file.write_text(current)
        if before is None:
            env.pop('CL_TRACE', None)
        else:
            env['CL_TRACE'] = before
