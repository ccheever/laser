"""Replay the route-clearance refusal test through the lowerer's actual K."""
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess


NAME = 'route_clearance_does_not_silently_accept_unsupported_requests'


def capture(tree, out, env):
    tests = tree / 'engine/core-engine/tests'
    owners = (tests / 'layout_env_1245/owners.rs').read_text()
    start = owners.index('#[test]\nfn ' + NAME + '(')
    test = owners[start:owners.index('\n}', start) + 2]
    call = 'contract::compile(&src).err().unwrap().id'
    assert test.count(call) == 1
    entry = tests / 'ce_clearance.rs'
    entry.write_text(Path('oracle/clearance.rs').read_text() + test.replace(call, 'observe(&src, attr)'))
    out.unlink(missing_ok=True)
    command = ['cargo', 'test', '--offline', '--locked', '-p', 'exact-core-engine',
               '--features', 'development', '--test', 'ce_clearance']
    log = out.with_suffix('.log')
    try:
        with log.open('w') as stream:
            subprocess.run(command, cwd=tree, env=dict(env, CE_CLEARANCE=str(out)), stdout=stream,
                           stderr=subprocess.STDOUT, check=True)
    finally:
        entry.unlink()
    assert 'test ' + NAME + ' ... ok' in log.read_text()
    assert len(out.read_text().splitlines()) == 6
    return dict(command=' '.join(command), case='owners::' + NAME,
                sha256=hashlib.sha256(out.read_bytes()).hexdigest())


def kernel(entries=('cl_check_owner_clearance', 'cl_values_check_style_value')):
    # Keep whole files verbatim in vendor, then select the reachable
    # declarations just as contract/lower/attributes/oracle/deps.py does.
    home = Path(os.environ.get('CE_GEOMETRY_PROVIDERS', '..'))
    files = sorted(p for p in Path('vendor').rglob('*.lsrk') if p.parts[1] != 'plan')
    files += [home / Path('vendor/base/006/' + n + '.lsrk') for n in ('fields', 'text')]
    files += [home / Path('vendor/kernel/schema/' + n + '.lsrk') for n in ('types', 'common')]
    files += [home / Path('native/vendor/schema/' + n + '.lsrk') for n in ('rom', 'rows')]
    declarations = {}
    for path in files:
        for part in re.split(r'\n(?=[^ \t\n])', path.read_text()):
            name = re.match(r'(?:pub )?(?:fn|const|record) (\w+)', part)
            if name:
                assert name[1] not in declarations, name[1]
                declarations[name[1]] = part.expandtabs(2)
    live = set()
    todo = list(entries)
    while todo:
        key = todo.pop()
        if key in live:
            continue
        live.add(key)
        for word in re.findall(r'\b\w+\b', declarations[key]):
            if word in declarations:
                todo.append(word)
    return '\n'.join(body for name, body in declarations.items() if name in live) + '\n'


def attrs(s):
    # The fixture contains literal attributes and one identifier.
    # Encode the lowerer's tags stream. Pass opaque expressions with
    # their ordinary kind zero, never evaluating a variable in the driver.
    raw = bytearray()
    offset = 0
    for part in re.finditer(r'([\w-]+)=("[^"]*"|\w+)(?: |$)', s):
        name = part[1].encode()
        string = part[2].startswith('"')
        value = json.loads(part[2]).encode() if string else b''
        assert part.start() == offset
        offset = part.end()
        raw.extend(struct.pack('<BII', string, len(name), len(value)) + name + value)
    assert offset == len(s)
    return raw


def generate(path):
    def literal(data):
        return 'b"' + ''.join('\\x%02x' % byte for byte in data) + '"'
    code = Path('oracle/clearance.lsrk').read_text()
    cases = path.read_text().splitlines()
    for i, line in enumerate(cases):
        src, attr, diagnostic, msg, style = json.loads(line)
        assert f'column {attr}\n' in src
        args = [attrs(attr), bytes([style]), diagnostic.encode(), msg.encode()]
        code += f'\n@export_abi\nfn test_ce_clearance_{i}() -> bool:\n'
        code += '  return ce_geometry_clearance(' + ','.join(
            key + ':' + literal(data) for key, data in zip(('a', 'rows', 'id', 'message'), args)) + ')\n'
    return code, len(cases)


def run(work, trace):
    from replay import verify
    code, count = generate(trace)
    source = kernel()
    check = 'if align and edges!=4: return SC_NONE'
    assert source.count(check) == 1
    mutant = source.replace(check, 'if align and edges==4: return SC_NONE')
    return verify(work, 'clearance', source, code, count, mutant, 'reverse the bottom alignment check')
