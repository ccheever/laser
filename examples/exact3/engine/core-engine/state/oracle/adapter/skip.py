"""Replay the same observations with the adapter, then skip one method at a time."""
import json
import os
import subprocess
from pathlib import Path

# Signature prefix and a plausible empty result in place of the K call.
SKIPS = {
    'journal': {
        'initial_writes<': 'Vec::new()',
        'write(': 'Write { slot: String::new(), value: String::new(), source: None }',
        'record_with_arrival(': '()',
    },
    'refusal': {
        'message(': 'String::new()',
        'key<': '""',
        'delivery(': '(Self::Named(""), Verdict::Accepted)',
    },
    'state': {
        'next_index(': '0',
        'since(': 'Vec::new()',
        'forget(': '0',
        'preferences(': '0',
        'font_points(': '0.',
        'layout_env(': 'Default::default()',
    },
    'clock_arm': {
        'len(': '0',
        'is_empty(': 'true',
        'posted_len(': '0',
        'take_posted(': 'Err(Verdict::AppRefused)',
        'restore_posted(': 'Ok(())',
        'set_captured_mode(': '()',
        'refuses_raw_clock(': 'false',
        'commit_arrival(': '()',
        'settle_timed_arrival(': 'Verdict::Accepted',
        'finish_timed_arrival(': '()',
        'post_at(': 'Verdict::Accepted',
        'clock_floor(': '0.',
        'post_worker_input(': 'Ok(Verdict::Accepted)',
    },
}


def probe(tmp):
    root = tmp / 'reference/workspace'
    package = root / 'engine/core-engine'
    src = package / 'src'
    lib = src / 'lib.rs'
    manifest = package / 'Cargo.toml'
    saved = {f: f.read_bytes() for f in [lib, manifest, *(src / (k+'.rs') for k in SKIPS)]}
    names = []
    try:
        # Use the fixed part of the stock harvest. The generated comparison
        # runs separately against K, once, outside this mutation loop.
        manifest.write_text(manifest.read_text().replace('[dev-dependencies]', '[dev-dependencies]\nlibm = "=0.2.16"'))
        module = Path('oracle/harvest.rs').read_text().replace('mod value_stream;', '')
        module = module[:module.index('    value_stream::generate(')] + module[module.index('    let plan = contract::compile'):]
        (src / 'state_oracle.rs').write_text(module)
        lib.write_text(lib.read_text() + '\n#[cfg(test)] mod state_oracle;\n')
        for file, methods in SKIPS.items():
            path = src / (file+'.rs')
            code = path.read_text()
            for signature, value in methods.items():
                name = signature[:-1]
                names.append(name)
                assert code.count('fn '+signature) == 1, name
                at = code.index('{', code.index('fn '+signature)) + 1
                branch = f'''
        if std::env::var("CE_STATE_SKIP").as_deref() == Ok("{name}") {{
            eprintln!("BYPASS {name}");
            return {value};
        }}
'''
                code = code[:at] + branch + code[at:]
            path.write_text(code)
        cmd = 'cargo test --offline --locked -p exact-core-engine --lib --no-run --message-format=json'
        with (tmp/'probe-build.log').open('w') as log:
            build = subprocess.run(cmd.split(), cwd=root, stderr=log, stdout=subprocess.PIPE, text=True)
            if build.returncode:
                log.write(build.stdout)
                build.check_returncode()
            output = build.stdout
        artifacts = [json.loads(line) for line in output.splitlines()]
        exe, = [a['executable'] for a in artifacts if a.get('executable')
                and a['target']['name'] == 'exact_core_engine' and a['profile']['test']]
        expected = Path('oracle/vectors.tsv').read_bytes()
        out = tmp/'probe.tsv'
        refusals = {}
        for name in ['', *names]:
            out.unlink(missing_ok=True)
            p = subprocess.run([exe, '--exact', 'state_oracle::state_vectors', '--nocapture'],
                               cwd=package, env=dict(os.environ, CE_STATE_SKIP=name, CE_VECTORS=str(out)),
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120, text=True)
            (tmp/('probe-'+(name or 'clean')+'.log')).write_text(p.stdout)
            if p.returncode == 0:
                assert '1 passed; 0 failed' in p.stdout
                actual = out.read_bytes()
                if not name:
                    assert expected == actual, 'clean adapter disagrees with oracle/vectors.tsv'
                    continue
                assert actual != expected, name
                refusals[name] = 'changed vectors'
            else:
                assert name and '1 failed' in p.stdout and 'panicked at' in p.stdout, p.stdout[-800:]
                refusals[name] = 'failed test'
            assert 'BYPASS '+name+'\n' in p.stdout, name
        print('Adapter bypasses refused', refusals, flush=True)
        return dict(build=cmd, vectors=expected.count(b'\n'), refused=refusals)
    finally:
        for path, content in saved.items():
            path.write_bytes(content)
        (src/'state_oracle.rs').write_bytes(Path('oracle/harvest.rs').read_bytes())
