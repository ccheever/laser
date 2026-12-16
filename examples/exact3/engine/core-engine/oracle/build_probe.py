"""Refuse omitted and substituted calls in the actual build adapter."""
from pathlib import Path
import os
import subprocess


def probe(c):
    root = c.scratch / 'build-skips'
    cwd = root / 'engine/core-engine'
    cwd.mkdir(parents=True, exist_ok=True)
    table = root / 'scene/tables/scene.json'
    table.parent.mkdir(parents=True, exist_ok=True)
    table.write_bytes((c.rust / 'scene/tables/scene.json').read_bytes())
    output = root / 'sides_visit.rs'
    code = Path('oracle/adapter/build.rs').read_text()
    edits = {
        'request': ('laser::ce_source_offer(&mut job, reply).unwrap()', '5u32'),
        'resize': ('laser::ce_buffers_accept(&mut buffers, step).unwrap()', '5u32'),
        'complete': ('laser::ce_source_complete(&mut job, op, ok).unwrap()', 'false'),
    }
    for name, (call, wrong) in edits.items():
        assert code.count(call) == 1, name
        code = code.replace(call, f'''{{
            match std::env::args().nth(1).as_deref() {{
                Some("skip-{name}") => {wrong},
                Some("replace-{name}") => {{ let _ = {call}; {wrong} }},
                _ => {call},
            }}
        }}''')
    source = root / 'adapter.rs'
    source.write_text(code)
    env = dict(os.environ, CE_SIDES_RS=str(c.abi / 'combined.rs'), OUT_DIR=str(root))
    subprocess.run(['rustc', '--edition=2021', '-Awarnings', '-L', c.abi, '-lstatic=combined',
                    source, '-o', root / 'adapter'], env=env, check=True)

    def sample(action):
        output.unlink(missing_ok=True)
        run = subprocess.run([root / 'adapter', action], cwd=cwd, env=env,
                             capture_output=True, timeout=10)
        return run.returncode, run.stdout, output.read_bytes() if output.exists() else None

    reference = sample('ordinary')
    assert reference[0] == 0 and reference[2] == Path('oracle/sides.txt').read_bytes()
    for name in edits:
        assert sample('skip-' + name) != reference, name
        assert sample('replace-' + name) != reference, name
    return dict(rejected_skips=list(edits), rejected_substitutions=list(edits),
                output_bytes=len(reference[2]))
