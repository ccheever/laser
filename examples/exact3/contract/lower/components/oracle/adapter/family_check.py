"""Run isolated family, checked shape and scope comparisons on the staged overlay."""
import os
from pathlib import Path
import shutil


def compare(work, overlay, run, kind="family"):
    trace = work / ('trace_' + kind)
    if trace.exists():
        shutil.rmtree(trace)
    trace.mkdir()
    env = os.environ
    original = Path(env['RUST_TREE']) / 'contract/lower/src/components_frames.rs'
    file = overlay / 'contract/lower/src/components_frames.rs'
    if kind == 'scope':
        file = file.with_name('components.rs')
    current = file.read_text()
    source = original.read_text()
    body = source[source.index('pub(crate) fn bundled_family('):]
    reference = body.replace('fn bundled_family(', 'fn reference_family(', 1)
    required = ('named', 'measures', 'fonts')
    if kind == 'shape':
        reference = ''
        required = ('shapes', 'type_table', 'project')
    if kind == 'scope':
        reference = ''
        required = ('scope', 'params', 'infer')
    cases = Path(__file__).resolve().parents[1] / (kind + '_differential.rs')
    cmd = ['cargo', 'test', '--offline', '--locked', '-p', 'contract-lower',
           '--lib', 'component_' + kind + '_differential']
    before = env.get('CL_TRACE')
    try:
        env['CL_TRACE'] = str(trace)
        file.write_text(current + ('\n#[cfg(test)]\n' + reference if reference else '') + '\n' + cases.read_text())
        output = run(cmd, kind + '_comparison', overlay)
        assert 'test result: ok. 1 passed' in output
        reached = sorted(p.name for p in trace.iterdir())
        for name in required:
            assert 'cl_components_' + name in reached, name
        result = dict(command=' '.join(cmd), passed=1, reached=reached)
        if kind == 'scope':
            rejected = []
            for op in ('CL_BYPASS', 'CL_REPLACE'):
                for name in required:
                    key = 'cl_components_' + name
                    marker = trace / key
                    marker.unlink(missing_ok=True)
                    env[op] = key
                    try:
                        failed = run(cmd, op + '_' + name, overlay, negative=True)
                        assert 'component_scope_differential ... FAILED' in failed
                        assert marker.exists() == (op == 'CL_REPLACE')
                        assert 'assertion' in failed if op == 'CL_REPLACE' else 'panicked' in failed
                        rejected.append(op + '_' + name)
                    finally:
                        del env[op]
            result['rejected'] = rejected
        return result
    finally:
        file.write_text(current)
        if before is None:
            env.pop('CL_TRACE', None)
        else:
            env['CL_TRACE'] = before
