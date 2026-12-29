"""Opt-in physical-layout pins for an S public header, not linker placement.

@ref LLP 0068.031.005#trial — author-written literals, checked by the caller's compiler.
"""
import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def check(source, record, pin, flags=()):
    # Load S only here: inspection of a machine artifact need not load the compiler.
    sys.path.insert(0, str(ROOT / 'r'))
    import laser
    from program import cid
    g = laser.program(source.resolve())
    t = ('struct', record)
    if record not in g.decls or g.decls[record][0] != 'struct' or g.size(t) is None:
        raise ValueError('pin requires a fixed word-only record')
    if set(pin) != {'size', 'align', 'offsets', 'widths'} or not isinstance(pin['offsets'], dict) or not isinstance(pin['widths'], dict):
        raise ValueError('pin requires size, align, offsets and widths')
    values = [pin['size'], pin['align'], *pin['offsets'].values(), *pin['widths'].values()]
    if any(type(x) is not int or x < 0 for x in values) or pin['align'] < 1:
        raise ValueError('layout literals must be nonnegative integers, alignment positive')
    names = {n for n, _ in g.fields(t)}
    if not names <= set(pin['offsets']):
        raise ValueError('pin must name every top-level field, including explicit padding')
    got = {'size': g.size(t), 'align': g.even(t), 'offsets': {}, 'widths': {}}
    if set(pin['widths']) != set(pin['offsets']):
        raise ValueError('every pinned field needs an exact byte width')
    for field in pin['offsets']:
        at, part = 0, t
        for name in field.split('.'):
            if not name.isidentifier() or not isinstance(part, tuple) or part[0] != 'struct':
                raise ValueError('only named record fields may be pinned')
            for n, sub in g.fields(part):
                if n == name:
                    part = sub
                    break
                at += g.size(sub)
            else:
                raise ValueError('no such field: ' + field)
        got['offsets'][field] = at
        got['widths'][field] = g.size(part)
    if got != pin:
        raise ValueError(f'S interpretation differs: {got}')
    with tempfile.TemporaryDirectory(prefix='laser-layout-') as tmp:
        d = Path(tmp)
        for suffix in ('h', 'c'):
            done = subprocess.run([sys.executable, '-B', str(ROOT / 'r/laser.py'), 'build', str(source.resolve()), '-o', str(d / ('api.' + suffix))], capture_output=True, text=True)
            if done.returncode:
                raise ValueError(done.stdout + done.stderr)
        def assertions(cname, alignment):
            def way(field):
                return field if alignment else '.'.join(cid(n) for n in field.split('.'))
            return '\n'.join([f'_Static_assert(sizeof({cname}) == {pin["size"]}, "pinned size");',
                *([f'_Static_assert(_Alignof({cname}) == {pin["align"]}, "pinned alignment");'] if alignment else []),
                *(f'_Static_assert(offsetof({cname}, {way(field)}) == {at}, "pinned {field}");' for field, at in pin['offsets'].items()),
                *(f'_Static_assert(sizeof((({cname} *)0)->{way(field)}) == {width}, "pinned width {field}");' for field, width in pin['widths'].items())])
        # Internal C intentionally permits unaligned places; its packed typedef has alignment 1.
        for suffix, name, aligned in [('h', record, True), ('c', g.c(t), False)]:
            c = d / ('check_' + suffix + '.c')
            c.write_text(f'#include <stddef.h>\n#include "api.{suffix}"\n' + assertions(name, aligned))
            done = subprocess.run(['clang', *flags, '-std=c11', '-fsyntax-only', '-I', str(ROOT / 'r'), str(c)], capture_output=True, text=True)
            if done.returncode:
                raise ValueError(done.stdout + done.stderr)
    return got


def main():
    args = sys.argv[1:]
    args, flags = (args[:args.index('--')], args[args.index('--') + 1:]) if '--' in args else (args, [])
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('source', type=Path)
    p.add_argument('record')
    p.add_argument('pin', type=Path)
    a = p.parse_args(args)
    try:
        got = check(a.source, a.record, json.loads(a.pin.read_text()), flags)
        print(f'{a.record}: pinned {got}; caller clang flags: {flags}')
        return 0
    except (ValueError, OSError, KeyError, TypeError) as e:
        print(str(e), file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
