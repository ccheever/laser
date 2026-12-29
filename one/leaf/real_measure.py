"""Report parsed denominator, unchanged full builds, and exposed real leaves.

@ref LLP 0068.032.002#trial — ordinary artifact and inline exposure are separate.
"""
import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path
import subprocess
import random
import sys
import tempfile
import time

from bitcheck import Diagram, source, validate
from verify import Unsupported, admit_declaration, read_symbol, require

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
TARGETS = (('cage', 'up8'), ('cage', 'ref'), ('loop', 'at_of'))


def timed(args):
    start = time.perf_counter_ns()
    done = subprocess.run([str(a) for a in args], capture_output=True, text=True)
    return dict(status=done.returncode, ms=(time.perf_counter_ns()-start)/1e6, stdout=done.stdout, stderr=done.stderr)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('ibex', type=Path)
    p.add_argument('--prepared', action='store_true', help='use the existing edits.prepare parenthesization in private temporary storage')
    a = p.parse_args()
    pin = 'f3e78e5204c19f3693653874c3f87e844485a865'
    revision = timed(['git', '-C', a.ibex, 'rev-parse', 'HEAD'])
    if revision['status']:
        p.error('consumer must be inside the pinned git checkout; an unversioned snapshot is not sufficient')
    require_revision = revision['stdout'].strip()
    if require_revision != pin:
        p.error('consumer checkout revision differs from the pinned input')
    expected = timed(['git', '-C', a.ibex, 'ls-tree', '--name-only', 'HEAD', '--', '.'])
    names = {x for x in expected['stdout'].splitlines() if x.endswith('.lsrr')}
    checked = timed(['git', '-C', a.ibex, 'diff', '--quiet', 'HEAD', '--', '.'])
    if expected['status'] or checked['status'] or names != {x.name for x in a.ibex.glob('*.lsrr')}:
        p.error('consumer source differs from HEAD')
    prepared_temp = None
    if a.prepared:
        import atexit
        sys.path.insert(0, str(ROOT / 'one/compile'))
        from edits import prepare
        prepared_temp = tempfile.TemporaryDirectory(prefix='laser-real-prepared-')
        atexit.register(prepared_temp.cleanup)
        a.ibex = prepare(a.ibex, Path(prepared_temp.name) / 'input').parent
    sys.path.insert(0, str(ROOT / 'r'))
    from syntax import Parser
    result = dict(pin=pin, checked_revision=require_revision, original_source_matches_head=True, prepared=a.prepared, source_hashes={}, files=[], declarations=0,
                  old_source_admitted=[], new_source_admitted=[], source_failures=[], builds={}, ordinary_artifact_verified=[], exposed=[])
    for path in sorted(a.ibex.glob('*.lsrr')):
        text = path.read_text()
        result['source_hashes'][path.name] = hashlib.sha256(text.encode()).hexdigest()
        parser = Parser(text, 0)
        decls = [d for d in parser.file() if d[0] in ('fn', 'pub')]
        result['files'].append(dict(path=path.name, functions=len(decls), parse_error_count=len(parser.errors)))
        result['declarations'] += len(decls)
        for d in decls:
            label = path.name + ':' + d[2]
            try:
                admit_declaration(d)
                result['old_source_admitted'].append(label)
            except Unsupported:
                pass
            # Signature screen keeps expensive type checking focused without
            # claiming any screened-out declaration has a known meaning.
            if d[4] not in ('u64', 'u32') or any(t != 'u64' or mode != 'read' for mode, _, t in d[3]) or len(d[5]) != 1 or d[5][0][0] != 'return':
                continue
            try:
                source(path, d[2], Diagram())
                result['new_source_admitted'].append(label)
            except (ValueError, RecursionError) as e:
                result['source_failures'].append(dict(declaration=label, category=type(e).__name__))
    with tempfile.TemporaryDirectory(prefix='laser-real-evidence-') as temp:
        folder = Path(temp)
        os.environ['LASER_CACHE'] = str(folder / 'cache')
        for mode in ('ordinary', 'parts'):
            out = folder / f'{mode}.o'
            args = [sys.executable, '-B', ROOT / 'r/laser.py', 'build', a.ibex / 'ibex.lsrr', '-o', out]
            args += ['--parts'] if mode == 'parts' else ['--target', 'arm64-macos']
            result['builds'][mode] = timed(args)
            entry = result['builds'][mode]
            entry['target_symbols'] = {}
            if entry['status']:
                entry['inspection'] = 'build failed'
                require(not a.prepared, 'prepared input did not build')
                continue
            entry['object_bytes'] = out.stat().st_size
            listing = timed(['nm', '-j', '-U', out])
            require(not listing['status'], 'could not list defined symbols')
            defined = set(listing['stdout'].splitlines())
            entry['inspection'] = 'listed defined symbols'
            for module, name in TARGETS:
                for symbol in (name, 'f_' + name):
                    outcomes = entry['target_symbols']
                    if '_' + symbol not in defined:
                        outcomes[symbol] = 'absent'
                        continue
                    try:
                        words = read_symbol(out, symbol)
                    except Unsupported:
                        outcomes[symbol] = 'present, could not extract'
                        continue
                    try:
                        answer, _ = validate(a.ibex / f'{module}.lsrr', name, words)
                    except (Unsupported, RecursionError):
                        outcomes[symbol] = 'present, comparison inconclusive'
                        continue
                    outcomes[symbol] = answer
                    require(answer == 'equivalent', 'ordinary symbol mismatch')
                    result['ordinary_artifact_verified'].append(dict(mode=mode, symbol=symbol))
        # Consumer declarations stay in temporary storage on this machine.
        # Neither their text nor their words/disassembly enter public evidence.
        lines = []
        cage = (a.ibex / 'cage.lsrr').read_text()
        lines.append(next(x for x in cage.splitlines() if x.startswith('const LOW:')))
        for module, name in TARGETS:
            original = (a.ibex / f'{module}.lsrr').read_text()
            line = next(x for x in original.splitlines() if x.startswith('inline fn ' + name + '('))
            lines.append(line)
            result_type = 'u64' if name == 'up8' else 'u32'
            lines.append(f'pub fn probe_{name}(x: u64) -> {result_type}: return {name}(x)')
        fixture = folder / 'exposed.lsrr'
        fixture.write_text('\n'.join(lines) + '\n')
        out = folder / 'exposed.o'
        result['builds']['exposed'] = timed([sys.executable, '-B', ROOT / 'r/laser.py', 'build', fixture, '--target', 'arm64-macos', '-o', out])
        require(not result['builds']['exposed']['status'], 'exposure build failed')
        lib = folder / 'exposed.dylib'
        linked = timed(['clang', '-dynamiclib', out, '-o', lib])
        result['builds']['exposed_link'] = linked
        require(not linked['status'], 'exposure link failed')
        native = ctypes.CDLL(str(lib))
        rng = random.Random(32002)
        inputs = [0, 1, 7, 8, (1 << 32)-1, 1 << 32, 1 << 63, (1 << 64)-1] + [rng.getrandbits(64) for _ in range(1000)]
        for module, name in TARGETS:
            words = read_symbol(out, 'probe_' + name)
            start = time.perf_counter_ns()
            try:
                answer, nodes = validate(a.ibex / f'{module}.lsrr', name, words)
                admission = 'original module'
            except Unsupported:
                answer, nodes = validate(fixture, name, words)
                admission = 'isolated exact declaration; original module rejected'
            require(answer == 'equivalent', 'exposure mismatch')
            result['exposed'].append(dict(source=module + '.lsrr:' + name, symbol='probe_' + name, answer=answer,
                                           admission=admission, instruction_count=len(words), nodes=nodes, validation_ms=(time.perf_counter_ns()-start)/1e6))
            fn = getattr(native, 'probe_' + name)
            fn.argtypes, fn.restype = [ctypes.c_uint64], ctypes.c_uint64 if name == 'up8' else ctypes.c_uint32
            for value in inputs:
                expected = ((value + 7) & ((1 << 64)-8)) if name == 'up8' else value & 0xffffffff
                require(fn(value) == expected, 'native consumer mismatch')
            result['exposed'][-1]['native_cases'] = len(inputs)
    for build in result['builds'].values():
        # Compiler diagnostics can quote private consumer source.
        build['diagnostic_lines'] = len(build.pop('stderr', '').splitlines())
        build.pop('stdout', None)
    verified = [row for row in result['exposed'] if row['answer'] == 'equivalent']
    result['assessment'] = dict(exposed_verified=len(verified),
                                exposed_beyond_ret=sum(row['instruction_count'] > 1 for row in verified),
                                ordinary_verified=len(result['ordinary_artifact_verified']))
    print(json.dumps(result, indent=2))
    if prepared_temp:
        prepared_temp.cleanup()


if __name__ == '__main__':
    main()
