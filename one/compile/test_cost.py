"""Regression evidence for the edit-cost experiments, including a PCH rejection.

@ref LLP 0068.032.000#test — unchanged timestamps, clean oracle, rejection and recovery.
"""
import os
import ctypes
from pathlib import Path
import shutil
import subprocess as sp
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def run():
    with tempfile.TemporaryDirectory(prefix='laser-cost-tests-') as tmp:
        d = Path(tmp)
        env = dict(os.environ, LASER_CACHE=str(d / 'cache'), LASER_UNITS='2500,4000,16000,48000')
        sp.run([sys.executable, '-B', ROOT / 'r/tests/edits.py'], env=env, check=True)
        helper, source, obj = d / 'helper.lsrr', d / 'shared.lsrr', d / 'shared.o'
        helper.write_text('const SHARED = 3\n')
        body = '\n'.join(f'pub fn answer{i}(n: u64) -> u64:\n\tvar x = n\n' + ''.join(f'\tx +%= {j}\n' for j in range(32)) + '\treturn x +% SHARED\n' for i in range(80))
        source.write_text('use helper\n' + body)
        with sp.Popen([sys.executable, '-B', ROOT / 'one/compile/session.py', source, '-o', obj], env=env, stdin=sp.PIPE, stdout=sp.PIPE, text=True) as session:
            assert session.stdout.readline() == 'ready\n'
            def request(code=0):
                session.stdin.write('build\n')
                session.stdin.flush()
                assert session.stdout.readline() == f'done {code}\n'
                return obj.read_bytes()
            first = request()
            stamp = helper.stat()
            helper.write_text('const SHARED = 5\n')
            os.utime(helper, ns=(stamp.st_atime_ns, stamp.st_mtime_ns))
            changed = request()
            assert first != changed
            clean = d / 'clean.o'
            sp.run([sys.executable, '-B', ROOT / 'r/laser.py', 'build', source, '--parts', '-o', clean], env=dict(env, LASER_CACHE=str(d / 'clean-cache')), check=True)
            assert changed == clean.read_bytes()
            lib = d / 'shared.dylib'
            sp.run(['clang', '-shared', str(obj), '-o', lib], check=True)
            f = ctypes.CDLL(str(lib)).answer0
            f.argtypes, f.restype = [ctypes.c_uint64], ctypes.c_uint64
            assert f(7) == 7 + sum(range(32)) + 5
            helper.write_text('const SHARED = ?\n')
            assert request(2) == changed
            helper.write_text('const SHARED = 3\n')
            assert request() == first
            session.stdin.close()
            session.wait(timeout=10)
        print('Shared constant edit invalidated caller units, clean bytes and native result agree; bad input/recovery passed')
        tools = d / 'tools'
        tools.mkdir()
        clang = tools / 'clang'
        clang.write_text('#!/bin/sh\nexec /usr/bin/clang "$@"\n# old\n')
        clang.chmod(0o755)
        tool_env = dict(env, PATH=str(tools) + os.pathsep + os.environ['PATH'])
        with sp.Popen([sys.executable, '-B', ROOT / 'one/compile/session.py', source, '-o', obj], env=tool_env, stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.PIPE, text=True) as session:
            assert session.stdout.readline() == 'ready\n'
            session.stdin.write('build\n')
            session.stdin.flush()
            assert session.stdout.readline() == 'done 0\n'
            stamp = clang.stat()
            clang.write_text(clang.read_text().replace('# old', '# new'))
            os.utime(clang, ns=(stamp.st_atime_ns, stamp.st_mtime_ns))
            out, err = session.communicate('build\n', timeout=10)
            assert session.returncode == 2 and 'compiler changed' in err and not out
        print('Equal-size equal-time native compiler wrapper replacement refused')
        # Test the AST cache itself, outside the ordinary object cache: adding an
        # earlier nested header is an unrecorded negative lookup, so this trial loses.
        sys.path.insert(0, str(ROOT / 'r'))
        import disk
        from prefix import command
        os.environ['LASER_CACHE'] = str(d / 'prefix-cache')
        disk.begin()
        front, fallback = d / 'front', d / 'fallback'
        front.mkdir()
        (fallback / 'feature').mkdir(parents=True)
        (fallback / 'feature/config.h').write_text('#define FEATURE 3\n')
        original = '#define UNIT 123u\n#define SHIP 1\n#include "rt.h"\n#include "feature/config.h"\nint answer(void) { return FEATURE; }\n'
        c, out = d / 'unit.c', d / 'unit.o'
        flags = ['clang', '-w', '-O3', '-I', str(front), '-I', str(fallback), '-I', str(ROOT / 'r'), '-c', '-o', str(out), str(c)]
        def built(use_prefix):
            c.write_text(original)
            cmd = command(flags) if use_prefix else flags
            sp.run(cmd, check=True)
            return out.read_bytes()
        initial = built(True)
        assert initial == built(False)
        p = fallback / 'feature/config.h'
        stamp = p.stat()
        p.write_text('#define FEATURE 5\n')
        os.utime(p, ns=(stamp.st_atime_ns, stamp.st_mtime_ns))
        changed = built(True)
        assert changed != initial and changed == built(False)
        (front / 'feature').mkdir()
        (front / 'feature/config.h').write_text('#define FEATURE 7\n')
        stale, clean = built(True), built(False)
        assert stale != clean, 'the proposed PCH negative-lookup rejection was not reproduced'
        print('PCH WITHDRAW: adding earlier nested header leaves a stale AST; ordinary compiler never uses this trial')
        print('Smaller-unit session invalidations and PCH dependency-edit checks passed')


if __name__ == '__main__':
    run()
