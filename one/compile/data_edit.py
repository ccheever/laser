"""Research harness for fixed-size text edits. Only the benchmark calls this.

@ref LLP 0068.032.000#second-experiment — typed literal payloads in a separate data unit.
The driver owns the temporary source, output and cache. Never used to publish an object.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import sys
from types import SimpleNamespace

from session import R, identity


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def location(blob, data):
    """Read the compiler's own thin Mach-O object. Require the exact initial payload."""
    magic, cpu, _, kind, count, size = struct.unpack_from('<6I', blob)
    require((magic, cpu, kind) == (0xfeedfacf, 0x100000c, 1), 'expected an arm64 object')
    at, found = 32, []
    end = at + size
    require(end <= len(blob) and count <= size // 8, 'bad load commands')
    for _ in range(count):
        cmd, n = struct.unpack_from('<II', blob, at)
        require(n >= 8 and at + n <= end, 'bad load command')
        if cmd == 25:
            sections, = struct.unpack_from('<I', blob, at + 64)
            require(n == 72 + 80 * sections, 'bad segment')
            for k in range(sections):
                name, seg, _, length, off, _, _, rels, flags = struct.unpack_from('<16s16sQQ5I', blob, at + 72 + 80*k)
                if name.rstrip(b'\0') == b'__ls_data':
                    require(seg.rstrip(b'\0') == b'__TEXT' and flags & 255 == 0 and not rels, 'unexpected section')
                    require(off >= end and length == len(data) and blob[off:off+length] == data, 'payload mismatch')
                    found.append(off)
        at += n
    require(at == end and len(found) == 1, 'expected exactly one data section')
    return found[0]


def digest(raw):
    return hashlib.sha256(raw).digest()


def unit(text):
    return SimpleNamespace(key='data:' + digest(text.encode()).hex(), text=lambda: text)


def install(folder, mode):
    import body
    import laser
    token = 'Lx_' + os.urandom(16).hex() + '_'
    marker = re.compile(token + r'([a-f0-9]+)_end')
    original = body.Body.e_str
    compile_units = laser.compiled
    template = folder / 'template'

    def literal(self, e, want):
        t, text = original(self, e, want)
        if t == ('loan', 'u8') and e[2]:
            # Mark only nonempty byte loans at their lowering site. Keep array
            # literals inline. A private cache never shares these marks.
            tag = token + bytes(e[2]).hex() + '_end'
            return t, f'(({self.g.c(t)}){{(u8 *){tag}, {len(e[2])}}})'
        return t, text

    def emit(units, flags, more, temp, out, jobs, fail, **kw):
        require(not more and kw == {'linked': ('-r',)}, 'parts object only')
        data = bytearray()

        def ref(match):
            start = len(data)
            data.extend(bytes.fromhex(match[1]))
            data.append(0)
            return f'(lx_data + {start})'

        code = []
        # Reuse the ordinary parts key for rendering unchanged units only.
        # Cache the original marked text with the single linked template.
        prior = {}
        if mode == 'patch' and template.exists():
            raw = template.read_bytes()
            require(len(raw) >= 68 and raw[:32] == digest(raw[32:]), 'template changed')
            start, = struct.unpack_from('<I', raw, 64)
            prior = json.loads(raw[68:start])
        rendered = {}
        for u in units:
            text = prior[u.key] if u.key in prior else u.text()
            rendered[u.key] = text
            require('lx_data' not in text, 'reserved test name')
            consumer = marker.sub(ref, text)
            require(token not in consumer, 'unexpanded marker')
            code.append(unit('extern const unsigned char lx_data[];\n' + consumer))
        require(data, 'benchmark requires byte literals')
        data = bytes(data)
        key = digest(repr((flags, [u.key for u in code], len(data))).encode())
        if prior:
            if key == raw[32:64]:
                blank = raw[start:]
                at = location(blank, bytes(len(data)))
                out.write_bytes(blank[:at] + data + blank[at+len(data):])
                return 0
        content = ('__attribute__((section("__TEXT,__ls_data"),used,aligned(1),visibility("hidden"))) '
                   'const unsigned char lx_data[] = {' + ','.join(map(str, data)) + '};\n')
        made = compile_units([*code, unit(content)], flags, more, temp, out, jobs, fail, **kw)
        blob = out.read_bytes()
        at = location(blob, data)
        if mode == 'patch':
            texts = json.dumps(rendered).encode()
            raw = key + struct.pack('<I', len(texts)+68) + texts + blob[:at] + bytes(len(data)) + blob[at+len(data):]
            temp_file = folder / 'next'
            temp_file.write_bytes(digest(raw) + raw)
            temp_file.replace(template)
        return made

    body.Body.e_str = literal
    laser.compiled = emit


def worker(folder, source, mode):
    """One explicit process for a fixed, private benchmark environment."""
    require(mode in ('patch', 'relink', 'ordinary'), 'bad experiment')
    sys.dont_write_bytecode, sys.pycache_prefix = True, os.devnull
    sys.path.insert(0, str(R))
    os.environ['LASER_CACHE'] = str(folder / 'cache')
    sys.argv = [str(R / 'laser.py'), 'build', str(source), '--parts', '-o', str(folder / 'edit.o')]
    import laser
    import names
    import kept
    import held
    import leads
    import promised
    import units

    def snapshot():
        clang, mark, sdk = units.compiler()
        return identity(), tuple(sorted(os.listdir(R))), mark, sdk, os.stat(clang).st_ctime_ns

    before = snapshot()
    names.own_in_c()
    kept.compiler_hash()
    if mode != 'ordinary':
        install(folder, mode)
    print('ready', flush=True)
    for request in sys.stdin:
        require(request.strip() == 'build' and snapshot() == before, 'restart experiment')
        pid = os.fork()
        if pid == 0:
            sys.stdout = sys.stderr
            sys.exit(laser.main())
        _, status = os.waitpid(pid, 0)
        require(snapshot() == before, 'compiler or headers changed')
        print('done', os.waitstatus_to_exitcode(status), flush=True)
