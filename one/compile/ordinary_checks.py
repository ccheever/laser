"""Public regression fixtures for ordinary edit evidence and its rejection gates."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess as sp
import sys
import tempfile
import traceback

from edits import R
from ordinary_edits import PROFILES, compiler_snapshot, diagnostics, native, private_root, qualification, require
from ordinary_env import clean_environment
from ordinary_validation import new_product, unchanged


def main():
    os.umask(0o077)
    base = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else None
    if base is not None:
        private_root(base)
    with tempfile.TemporaryDirectory(prefix='ordinary-checks-', dir=base) as tmp:
        d = Path(tmp)
        sample = d / 'compiler-copy'
        sample.mkdir()
        (sample / 'compiler').write_bytes(b'old')
        identity = compiler_snapshot(sample)
        require(compiler_snapshot(sample) == identity, 'compiler identity is unstable')
        (sample / 'compiler').write_bytes(b'new')
        require(compiler_snapshot(sample) != identity, 'changed compiler retained its identity')
        poisoned = dict(os.environ, CCC_OVERRIDE_OPTIONS='+-O0', CLANG_CONFIG_FILE_USER_DIR='ignored', CFLAGS='-O0', DYLD_INSERT_LIBRARIES='ignored')
        safe = clean_environment(poisoned)
        require(all(k not in safe for k in ('CCC_OVERRIDE_OPTIONS', 'CLANG_CONFIG_FILE_USER_DIR', 'CFLAGS', 'DYLD_INSERT_LIBRARIES')), 'ambient compiler override survived')
        stale = d / 'stale.o'
        stale.write_bytes(b'old')
        invoked = []
        try:
            new_product(stale, lambda: invoked.append(True))
        except ValueError:
            pass
        else:
            raise ValueError('existing reference output was accepted')
        require(not invoked, 'existing reference output launched its compiler')
        try:
            new_product(d / 'missing.o', lambda: sp.CompletedProcess([], 0, b'', b''))
        except ValueError:
            pass
        else:
            raise ValueError('success without publication was accepted')
        state = {'calls': 0, 'blob': b'good'}
        def transient():
            state['calls'] += 1
            state['blob'] = b'wrong' if state['calls'] == 2 else b'good'
            return 1.
        try:
            unchanged(b'good', transient, lambda: state['blob'])
        except ValueError:
            pass
        else:
            raise ValueError('transient unchanged-output error was accepted')
        require(state['calls'] == 2, 'unchanged control was not checked immediately')
        print('Environment overrides, stale reference outputs, missing publication and transient unchanged outputs were rejected')
        # A duplicate optimized result and a fallback may retain descriptive rows,
        # but neither may earn partial-gain qualification.
        rows = [{'applicable': dict.fromkeys(PROFILES, True), 'native_returncode': 0} for _ in range(24)]
        require(qualification(rows, 'small', False), 'complete applicable rows were not admitted')
        rows[-1]['applicable']['small'] = False
        require(not qualification(rows, 'small', False), 'duplicate executable variant earned credit')
        rows[-1]['applicable']['small'] = True
        require(not qualification(rows, 'small', True), 'fallback earned unchanged-optimization credit')
        rows[-1]['native_returncode'] = -5
        require(not qualification(rows, 'small', False), 'trapped corpus earned complete-corpus credit')
        previous_umask = os.umask(0)
        secured = d / 'secured'
        private_root(secured)
        (secured / 'secret').write_text('private fixture')
        require(stat.S_IMODE(secured.stat().st_mode) == 0o700 and stat.S_IMODE((secured / 'secret').stat().st_mode) == 0o600, 'permissive umask escaped private containment')
        os.umask(previous_umask)
        part, source = d / 'part.lsr', d / 'checks.lsr'
        helper = 'fn plus(x: u32) -> u32: return x + 3\n'
        app = 'use part\npub fn checked(xs: u32[], i: u32) -> u32: return plus(xs[i])\n'
        source.write_text(app)
        part.write_text(helper)
        caller = d / 'caller.c'
        caller.write_text('''#include "api.h"
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
int main(int argc, char **argv) {
 struct rlimit no_core = {0,0}; if (setrlimit(RLIMIT_CORE,&no_core)) return 2;
 uint32_t xs[] = {4, UINT32_MAX}; unsigned which = argc > 1 ? atoi(argv[1]) : 0;
 printf("%u\\n", checked(which == 2 ? 0 : xs, which == 2 ? 1 : 2, which == 1 ? 2 : which == 3 ? 1 : 0));
}
''')
        observations = {}
        for mode in ('bytecode', 'small', 'single'):
            part.write_text(helper)
            source.write_text(app)
            out = d / mode
            out.mkdir(mode=0o700)
            env = dict(clean_environment(), LASER_CACHE=str(out / 'cache'))
            if PROFILES[mode]:
                env['LASER_UNITS'] = PROFILES[mode]
            else:
                env.pop('LASER_UNITS', None)
            obj = out / 'checked.o'
            def build(good=True, flags=()):
                done = sp.run([sys.executable, '-B', R / 'laser.py', 'build', source, '--parts', '--jobs', '2', '-o', obj, *flags], env=env, capture_output=True)
                diagnostics(d, done.stdout + done.stderr)
                require((done.returncode == 0) == good, 'build acceptance did not match the public fixture')
                return obj.read_bytes()
            first = build()
            done = sp.run([sys.executable, '-B', R / 'laser.py', 'build', source, '--jobs', '2', '-o', out / 'api.h'], env=env, capture_output=True)
            diagnostics(d, done.stdout + done.stderr)
            require(done.returncode == 0, 'public header failed')
            done = sp.run(['clang', '-O3', '-I', out, obj, caller, '-o', out / 'caller'], capture_output=True)
            diagnostics(d, done.stdout + done.stderr)
            require(done.returncode == 0, 'public native fixture link failed')
            results = [sp.run([out / 'caller', str(i)], capture_output=True) for i in range(4)]
            require(results[0].returncode == 0 and results[0].stdout == b'7\n', 'valid checked fixture failed')
            require(all(p.returncode < 0 and b'stopped:' in p.stderr for p in results[1:]), 'runtime checks were not retained')
            observations[mode] = [(p.returncode, p.stdout, p.stderr) for p in results]
            stamp = part.stat()
            part.write_text(helper.replace('+ 3', '+ 6'))
            os.utime(part, ns=(stamp.st_atime_ns, stamp.st_mtime_ns))
            changed = build()
            require(changed != first, 'equal-time shared helper edit was stale')
            with tempfile.TemporaryDirectory(dir=out) as empty:
                require(not list(Path(empty).iterdir()), 'fresh fixture cache not empty')
                done = sp.run([sys.executable, '-B', R / 'laser.py', 'build', source, '--parts', '--jobs', '2', '-o', out / 'fresh.o'], env=dict(env, LASER_CACHE=empty), capture_output=True)
                diagnostics(d, done.stdout + done.stderr)
                require(done.returncode == 0 and (out / 'fresh.o').read_bytes() == changed, 'fresh fixture oracle mismatch')
            part.write_text(helper.replace('x + 3', 'PRIVATE_EXPRESSION_MARKER'))
            require(build(False) == changed, 'invalid helper replaced the previous good object')
            part.write_text(helper)
            source.write_text(app + 'fn unused(x: u32) -> u32: return PRIVATE_EXPRESSION_MARKER\n')
            require(build(False) == changed, 'unused invalid declaration replaced previous output')
            source.write_text(app)
            require(build() == first, 'correction did not recover original object')
            promised = helper.replace(': return x + 3', ':\n\tships no check\n\treturn x +% 3')
            part.write_text(promised)
            checked = build()
            part.write_text(promised.replace('+%', '+'))
            require(build(False) == checked, 'failed machine promise replaced previous output')
            part.write_text(helper)
            require(build() == first, 'machine promise recovery changed output')
            before_flags = set((out / 'cache').glob('*.o'))
            build(flags=('--flags=-O2',))
            require(set((out / 'cache').glob('*.o')) != before_flags, 'changed compiler flags reused all old keys')
        reference = observations['bytecode']
        require(all(v == reference for v in observations.values()), 'native failure outcomes differ across profiles')
        print('Bounds, null, overflow, helper edits, fresh objects, rejected unused code, machine promises, flags and recovery passed')
        trap = d / 'trap.c'
        trap.write_text('unsigned s_num_text(double x, unsigned char *p) { __builtin_trap(); }\n')
        sp.run(['clang', '-c', trap, '-o', d / 'trap.o'], check=True, capture_output=True)
        stubs = d / 'empty.c'
        stubs.write_text('')
        one = native(d, d / 'trap.o', stubs, 'trap-one')
        two = native(d, d / 'trap.o', stubs, 'trap-two')
        require(one == two and one[0] < 0, 'isolated native trap comparison failed')
        print('Isolated native traps retained matching signal outcomes; qualification rejected them')
        loop = d / 'loop.c'
        loop.write_text('unsigned s_num_text(double x, unsigned char *p) { volatile int spin=1; if(x!=x) while(spin){} return 0; }\n')
        sp.run(['clang', '-c', loop, '-o', d / 'loop.o'], check=True, capture_output=True)
        try:
            native(d, d / 'loop.o', stubs, 'loop', timeout=3)
        except ValueError as exc:
            require(str(exc) == 'native probe timed out', 'unexpected native failure')
            require(b'native probe timed out\nnative-ready' in (d / 'private-diagnostics.log').read_bytes(),
                    'probe timed out before entering native code')
        else:
            raise ValueError('a divergent probe was accepted')
        print('A native loop on NaN failed validation within the probe timeout')
        # Force the compiler's supported fallback and inspect actual effective flags.
        tools = d / 'tools'
        tools.mkdir()
        clang = tools / 'clang'
        clang.write_text('''#!/bin/sh
case " $* " in
 *" -c "*) case " $* " in *" -O1 "*|*" -O0 "*) ;; *) echo "clang: error: clang frontend command failed with exit code 139" >&2; exit 139;; esac;;
esac
exec /usr/bin/clang "$@"
''')
        clang.chmod(0o700)
        fallback = d / 'fallback'
        fallback.mkdir(mode=0o700)
        command = [sys.executable, '-B', Path(__file__).with_name('floor_worker.py'), fallback, source]
        with open(d / 'fallback-private.log', 'ab') as log, sp.Popen(command, env=dict(clean_environment(), PATH=str(tools) + os.pathsep + os.environ['PATH']), stdin=sp.PIPE, stdout=sp.PIPE, stderr=log, text=True) as p:
            require(p.stdout.readline() == 'ready\n', 'fallback worker did not start')
            p.stdin.write('build\n')
            p.stdin.flush()
            require(p.stdout.readline() == 'done 0\n', 'fallback worker did not finish')
            phase = json.loads((fallback / 'phases.json').read_text())
            compiles = [x for x in phase['processes'] if x['kind'] == 'compile']
            require(any(x['exit_status'] != 0 for x in compiles) and any(x['exit_status'] == 0 and '-O1' in x['optimization_flags'] for x in compiles), 'effective optimization fallback was not recorded')
            p.stdin.close()
        print('Forced native fallback recorded its failure and effective -O1 flags')
        # A wrapper refuses to run if the optimization override survives into
        # the actual compiler's environment, rather than trusting argv alone.
        guard = d / 'guard-tools'
        guard.mkdir()
        guarded_clang = guard / 'clang'
        guarded_clang.write_text('#!/bin/sh\nif test -n "$CCC_OVERRIDE_OPTIONS"; then exit 99; fi\nexec /usr/bin/clang "$@"\n')
        guarded_clang.chmod(0o700)
        guarded = d / 'override-control'
        guarded.mkdir(mode=0o700)
        with open(d / 'override-private.log', 'ab') as log, sp.Popen([sys.executable, '-B', Path(__file__).with_name('floor_worker.py'), guarded, source], env=dict(os.environ, PATH=str(guard) + os.pathsep + os.environ['PATH'], CCC_OVERRIDE_OPTIONS='+-O0'), stdin=sp.PIPE, stdout=sp.PIPE, stderr=log, text=True) as p:
            require(p.stdout.readline() == 'ready\n', 'override guard worker did not start')
            p.stdin.write('build\n')
            p.stdin.flush()
            require(p.stdout.readline() == 'done 0\n', 'optimization override reached the compiler')
            p.stdin.close()
        print('Inherited optimization override was removed before the actual compiler ran')
        # Deliberately invalid local text under a permissive umask: no marker may
        # reach the public stdout/stderr channels of the benchmark.
        fixture = d / 'private-input'
        fixture.mkdir()
        (fixture / 'ibex.lsr').write_text('use digits\npub fn valid(x: u32) -> u32: return x\n')
        (fixture / 'digits.lsr').write_text('fn hidden(x: u32) -> u32: return PRIVATE_EXPRESSION_MARKER\n')
        for n in ('heap', 'loop'):
            (fixture / (n + '.lsr')).write_text('// public placeholder\n')
        private_out = d / 'private-output'
        runner = 'import os,runpy,sys; os.umask(0); sys.argv=sys.argv[1:]; sys.path.insert(0,os.path.dirname(sys.argv[0])); runpy.run_path(sys.argv[0],run_name="__main__")'
        done = sp.run([sys.executable, '-B', '-c', runner, Path(__file__).with_name('ordinary_edits.py'), fixture, private_out, '1'], capture_output=True)
        require(done.returncode != 0 and b'PRIVATE_EXPRESSION_MARKER' not in done.stdout + done.stderr, 'private diagnostic escaped')
        require(stat.S_IMODE(private_out.stat().st_mode) == 0o700, 'private benchmark output root is permissive')
        require(any(b'PRIVATE_EXPRESSION_MARKER' in p.read_bytes() for p in private_out.rglob('*diagnostics.log')), 'private diagnostic fixture did not reach its guarded channel')
        require(all(stat.S_IMODE(p.stat().st_mode) == 0o600 for p in private_out.rglob('*diagnostics.log')), 'private diagnostic permissions are permissive')
        floor_out = d / 'private-floor'
        done = sp.run([sys.executable, '-B', '-c', runner, Path(__file__).with_name('ordinary_floor.py'), fixture, floor_out], capture_output=True)
        require(done.returncode != 0 and b'PRIVATE_EXPRESSION_MARKER' not in done.stdout + done.stderr, 'private floor diagnostic escaped')
        require(stat.S_IMODE(floor_out.stat().st_mode) == 0o700, 'private floor root is permissive')
        require(any(b'PRIVATE_EXPRESSION_MARKER' in p.read_bytes() for p in floor_out.rglob('*diagnostics.log')), 'private floor diagnostic was not exercised')
        print('Permissive-umask invalid input stayed private; distinct-variant and optimization gates passed')


if __name__ == '__main__':
    try:
        main()
    except Exception:
        if len(sys.argv) > 1 and Path(sys.argv[1]).is_dir():
            diagnostics(Path(sys.argv[1]), traceback.format_exc().encode())
        print('Ordinary public regression failed; retain local evidence and withhold qualification.', file=sys.stderr)
        raise SystemExit(1)
