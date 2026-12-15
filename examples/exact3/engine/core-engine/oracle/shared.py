"""Check the published interfaces as sibling modules and in the joined library."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile


def stage(root):
    root.mkdir(exist_ok=True, parents=True)
    shutil.copy('types.lsrk', root)
    for path in Path('shared').glob('*.lsrk'):
        shutil.copy(path, root)


def posted(root, bindings, archive, run):
    env = dict(os.environ, CE_POSTED_BINDINGS=str(bindings.resolve()),
               CE_POSTED_CASES=str(Path('engine/oracle/cases.jsonl').resolve()))
    run('rustc', '--edition=2021', '-Awarnings', 'shared/posted_driver.rs',
        '-L', archive.parent, '-lstatic=' + archive.stem[3:], '-o', root / 'posted_driver', env=env)
    return int(run(root / 'posted_driver'))


def run(*args, **opts):
    return subprocess.check_output(args, text=True, **opts)


def mutation(name):
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        root = Path(work)
        stage(root)
        print(run(os.environ['LASER'], 'test', root / (name + '_test.lsrk')))
        if name == 'posted':
            wasm = root / 'posted.wasm'
            run(os.environ['LASER'], 'build', root / 'posted_test.lsrk', '--lean', '--release',
                '--target=wasm32', '-o', wasm)
            run('node', 'shared/posted_wasm.js', wasm, 'contracts')
            archive = root / 'libposted.a'
            run(os.environ['LASER'], 'build', root / 'posted.lsrk', '--lean', '--release',
                '--target=native64', '--emit-abi', root, '--static-lib', archive)
            print(posted(root, root / 'posted.rs', archive, run))


if __name__ == '__main__':
    mutation(sys.argv[1])


def posted_adapter(c):
    import stack
    import stock
    stock.artifacts(c)
    src = c.rust / 'engine/core-engine/src'
    data = (src / 'lib.rs').read_text()
    order = (src / 'clock_arm.rs').read_text()
    header = data[data.index('const QUEUE_BOUND:'):].split('\n', 1)[0] + '\n'
    header += data[data.index('struct QueuedInput {'):].split('\n}', 1)[0] + '\n}\n'
    header += 'mod clock_arm {\n' + order[order.index('#[derive('):].split('\n}', 1)[0] + '\n}\n}\n'
    adapter = Path('oracle/adapter/typed_queue.rs').read_text()
    faults = {
        'new': ('ce_ring_new()', 'ce_bindings::CeInputRing {head: 0, count: 1}'),
        'vacancy': ('ce_ring_vacancy(self.ring)', '0'),
        'post': ('ce_ring_post(&mut self.ring, &mut self.rows[..], &row)', 'id'),
        'read': ('ce_ring_read(self.ring, &self.rows[..], index)', 'ce_bindings::CeQueuedInput::default()'),
        'take': ('ce_ring_take(&mut self.ring, &mut self.rows[..])', 'ce_bindings::CeQueuedInput::default()'),
    }
    for label, (body, replacement) in faults.items():
        call = 'ce_bindings::' + body + '.unwrap()'
        assert adapter.count(call) == 1
        adapter = adapter.replace(call, 'if std::env::args().nth(1).as_deref() == Some("' +
                                  label + '") { ' + replacement + ' } else { ' + call + ' }')
    driver = c.scratch / 'ce_posted_adapter.rs'
    driver.write_text(header + adapter + Path('shared/posted_adapter.rs').read_text())
    output = stack.driver(c, driver, ['--cfg', 'exact_native', '-L', c.abi,
                                     '-lstatic=combined', '-Cstrip=debuginfo'])
    for name in faults:
        failure = subprocess.run([driver.with_suffix(''), name], capture_output=True, text=True)
        assert failure.returncode and 'panicked at' in failure.stderr, (name, failure)
    return dict(transfers=int(output), rejected_skips=list(faults), oracle=stock.description)


def probe(c):
    root = c.scratch / 'shared'
    stage(root)
    results = {}
    for path in sorted(Path('shared').glob('*_test.lsrk')):
        name = path.name.removesuffix('_test.lsrk')
        source = root / path.name
        text = c.run(c.laser, 'test', source)
        print(text.strip(), flush=True)
        passed, total = map(int, re.search(r'(\d+)/(\d+) passed', text).groups())
        assert passed == total and passed > 0
        data = results[name] = dict(tests=passed, arms=['Native -O3', 'ASan/UBSan', 'Pilot'],
                                    sha256=hashlib.sha256((root / (name + '.lsrk')).read_bytes()).hexdigest())
        wasm = source.with_suffix('.wasm')
        for arch in ['native64', 'wasm32']:
            target = ['-o', wasm] if arch == 'wasm32' else [
                '--emit-abi', root / 'abi', '--static-lib', root / 'abi' / ('lib' + name + '.a')]
            build = c.run(c.laser, 'build', source, '--lean', '--release', '--target=' + arch, *target)
            assert 'LEAN' in build, build[-600:]
            data[arch] = re.search(r'LEAN (\d+/\d+)', build)[1]
        data['wasm_tests'] = int(c.run('node', 'oracle/wasm_test.js', wasm))
        assert data['wasm_tests'] == total
    data = results['posted']
    data['sibling_wasm'] = int(c.run('node', 'shared/posted_wasm.js', root / 'posted_test.wasm', 'contracts'))
    data['joined_native'] = posted(root, c.abi / 'combined.rs', c.abi / 'libcombined.a', run)
    data['joined_wasm'] = int(c.run('node', 'shared/posted_wasm.js', c.scratch / 'combined.wasm'))
    assert data['joined_native'] == data['joined_wasm'] == data['sibling_wasm'] > 0
    data.update(posted_adapter(c))
    return results
