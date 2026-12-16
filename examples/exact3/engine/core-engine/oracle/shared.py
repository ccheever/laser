"""Check the published interfaces as sibling modules and in the joined library."""
import hashlib
import clock_link
import paint_link
import publication_link
import scope_link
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
    (root / 'clock_reads.lsrk').write_text(clock_link.source())
    (root / "paint_reads.lsrk").write_text(paint_link.sibling())
    (root / "build_cursor.lsrk").write_text("pub " + paint_link.cursor())
    (root / "drive_clock.lsrk").write_text("pub " + clock_link.drive())
    (root / "publication.lsrk").write_text(publication_link.sibling())
    (root / "scope.lsrk").write_text(scope_link.source())
    (root / "drain.lsrk").write_text("pub " + publication_link.drain())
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


def mutation(name, *, fast=False):
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        root = Path(work)
        stage(root)
        wasm = root / (name + '.wasm')
        run(os.environ['LASER'], 'build', root / (name + '_test.lsrk'), '--lean', '--release',
            '--target=wasm32', '-o', wasm)
        run('node', 'oracle/wasm_test.js', wasm)
        if fast:
            return
        print(run(os.environ['LASER'], 'test', root / (name + '_test.lsrk')))
        probe = Path('shared') / (name + '_wasm.js')
        if probe.exists():
            run('node', probe, wasm, 'contracts')
        if name == 'posted':
            archive = root / 'libposted.a'
            run(os.environ['LASER'], 'build', root / 'posted.lsrk', '--lean', '--release',
                '--target=native64', '--emit-abi', root, '--static-lib', archive)
            print(posted(root, root / 'posted.rs', archive, run))


if __name__ == '__main__':
    assert sys.argv[2:] in ([], ['--fast'])
    mutation(sys.argv[1], fast=bool(sys.argv[2:]))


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
    import build_probe
    for path in sorted(Path('shared').glob('*_test.lsrk')):
        name = path.name.removesuffix('_test.lsrk')
        source = root / path.name
        text = c.run(c.laser, 'test', source)
        print(text.strip(), flush=True)
        passed, total = map(int, re.search(r'(\d+)/(\d+) passed', text).groups())
        assert passed == total and passed > 0
        data = results[name] = dict(tests=passed, arms=['Native -O3', 'ASan/UBSan', 'Pilot'],
                                    test_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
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
        probe = Path('shared') / (name + '_wasm.js')
        if probe.exists() and name != 'posted':
            c.run('node', probe, wasm, 'contracts')
    results['shell'].update(shell_adapter(c))
    results['clock_source']['completed'] = clock_adapter(c)
    driver = c.scratch / 'journal_store_driver.rs'
    shutil.copy('shared/journal_store_driver.rs', driver)
    c.run('rustc', '--edition=2021', '-Awarnings','-L',c.abi,'-lstatic=combined',driver,'-o',driver.with_suffix(''))
    results['journal_store']['suffixes'] = int(c.run(driver.with_suffix('')))
    data = results['posted']
    data['sibling_wasm'] = int(c.run('node', 'shared/posted_wasm.js', root / 'posted_test.wasm', 'contracts'))
    data['joined_native'] = posted(root, c.abi / 'combined.rs', c.abi / 'libcombined.a', run)
    data['joined_wasm'] = int(c.run('node', 'shared/posted_wasm.js', c.scratch / 'combined.wasm'))
    assert data['joined_native'] == data['joined_wasm'] == data['sibling_wasm'] > 0
    data.update(posted_adapter(c))
    results["build_store"].update(build_probe.probe(c))
    return results

def shell_adapter(c):
    from adapter import shell
    from adapter.engine import replace
    src = c.rust / 'engine/core-engine/src'
    viewport = (src / 'viewport.rs').read_text()
    start = viewport.index('pub(super) fn after(')
    after = viewport[start:viewport.index('\n}\n', start)+2]
    fixture = Path('engine/oracle/retire.rs').read_text().replace(
        '// AFTER', after.removeprefix('pub(super) '))
    fixture += '\nmod ce_bindings { include!("abi/combined.rs"); }\n'
    methods = [Path('oracle/adapter', name + '.rs').read_text() for name in ('layout_take','retire')]
    fixture = shell.retirement(replace(fixture,'    // PINNED_METHODS','\n'.join(methods)),replace)
    fixture = replace(fixture,'retired: false,', """shell: {
                        let mut shell = ce_bindings::ce_shell_new(7,1,1,1,1,0,1,0,1,1,1,1,1,1,0,1).unwrap();
                        if flags & 1 != 0 { ce_bindings::ce_shell_open(&mut shell,1,1).unwrap(); }
                        ce_bindings::ce_shell_exchange_closed(&mut shell,(flags>>2)&1).unwrap();
                        shell
                    },""")
    fixture = replace(fixture,'probe.retired &&','probe.shell.retired != 0 && probe.shell.session == 0 &&')
    fixture = replace(fixture, 'rows.push(tape.0.replace(0));', """assert_eq!(probe.shell.closed != 0,probe.closed.is_some());
                    rows.push(tape.0.replace(0));""")
    faults = ['ce_shell_open', 'ce_shell_exchange_closed', 'ce_shell_retire', 'ce_shell_detach']
    for name in faults:
        # Keep the Rust operation but omit its K transition. A correct
        # replay must disagree with at least one pinned callback trace.
        pattern = r'ce_bindings::' + name + r'\(.*?\)\.unwrap\(\);'
        fixture, edits = re.subn(pattern, lambda m: 'if std::env::args().nth(1).as_deref() != Some("' +
                                 name + '") { ' + m[0] + ' }', fixture)
        assert edits, name
    source = c.scratch / 'shell_retire.rs'
    source.write_text(fixture)
    c.run('rustc', '--edition=2021', '-Awarnings','-L',c.abi,'-lstatic=combined',source,'-o',source.with_suffix(''))
    actual = c.run(source.with_suffix(''))
    reference = Path('engine/oracle/retire.jsonl').read_text().splitlines()
    assert list(map(json.loads,actual.splitlines())) == list(map(json.loads,reference))
    for name in faults:
        bad = subprocess.run([source.with_suffix(''), name], capture_output=True, text=True)
        if bad.returncode:
            assert 'panicked at' in bad.stderr, bad.stderr
        else:
            assert actual != bad.stdout, name
    return dict(retirement_traces=len(reference), rejected_skips=faults)

def clock_adapter(c):
    code = (c.rust / 'engine/core-engine/src/clock_arm.rs').read_text()
    start = code.index('pub(super) fn clamp_clock(')
    plan = (c.rust / 'engine/core-plan/src/state.rs').read_text()
    maximum = next(line for line in plan.splitlines() if line.startswith('pub const MAX_CLOCK:'))
    source = c.scratch / 'clock_source_driver.rs'
    source.write_text(maximum + '\n' + code[start:code.index('\n}', start)+2].removeprefix('pub(super) ') +
                      '\n' + Path('shared/clock_source_driver.rs').read_text())
    c.run('rustc', '--edition=2021', '-Awarnings', '-L', c.abi, '-lstatic=combined', source,
          '-o', source.with_suffix(''))
    return int(c.run(source.with_suffix('')))
