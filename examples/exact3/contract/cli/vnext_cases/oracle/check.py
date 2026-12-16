import json
import os
import platform
import re
import shutil
import struct
import subprocess as sp
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR'])
tree = Path(os.environ['RUST_TREE']).resolve()
cli = tree / 'contract/cli'
laser = os.environ['LASER']
commands = []
if platform.system() == "Darwin": os.environ["CCC_OVERRIDE_OPTIONS"] = "x-fuse-ld=lld"


def run(*cmd, cwd=work, **kw):
    if cmd[0] == 'rustc' and '--extern' in cmd:
        commands.append('rustc --edition=2024 --test collect.rs <Cargo dependencies> -o collect')
    else:
        commands.append(' '.join(map(str, cmd)).replace(str(work), '$TMPDIR').replace(laser, '$LASER'))
    proc = sp.run(cmd, cwd=cwd, stdout=sp.PIPE, text=True, **kw)
    if proc.returncode:
        print(proc.stdout[-1800:])
        proc.check_returncode()
    return proc.stdout


def build():
    data = run('cargo', 'test', '--locked', '--offline', '-p', 'contract',
               '--test', 'it', '--test', 'vnext', '--no-run', '--message-format=json', cwd=tree)
    deps = {}
    dirs = set()
    for item in map(json.loads, data.splitlines()):
        if item['reason'] != 'compiler-artifact':
            continue
        for name in item['filenames']:
            dirs.add(Path(name).parent)
            if name.endswith('.rlib'):
                deps[item['target']['name']] = Path(name)
    args = []
    for path in sorted(dirs):
        args.extend(['-L', 'dependency=' + str(path)])
    for name in ['contract', 'contract_syntax', 'serde_json', 'exact_plan']:
        args.extend(['--extern', name + '=' + str(deps[name])])
    return args


def harvest():
    args = build()
    (work/'llp1259.rs').write_text((cli/'tests/it/llp1259.rs').read_text().replace(
        'contract::compile(', 'crate::capture::compile('))
    shutil.copy('oracle/capture.rs', work)
    (work/'collect.rs').write_text('mod capture; mod llp1259;\n')
    run('rustc', '--edition=2024', '--test', 'collect.rs', *args, '-o', 'collect')
    path = work/'rows'
    path.write_text('')
    print(run('./collect', '--test-threads=1', env=dict(os.environ, CAPTURE=str(path))))
    return list(map(json.loads, path.read_text().splitlines()))


def lit(data):
    return 'b"' + ''.join(chr(x) if 32 <= x < 127 and x not in (34, 92)
                          else '\\x%02x' % x for x in data) + '"'


def stage(rows):
    for path in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(path, work)
    syntax = Path('vendor/contract/syntax')
    src = ['from "text.lsrk" import base_validate, base_scalar',
           'from "radix.lsrk" import base_nibble']
    for file in ['shared', 'lex/grammar_table', 'lex/text', 'lex/lex_raw']:
        original = Path('../../syntax') / (file+'.lsrk')
        copy = syntax / (file+'.lsrk')
        assert original.read_bytes() == copy.read_bytes()
        src.append(copy.read_text())
    src.append(Path('scan.lsrk').read_text())
    for i, row in enumerate(rows):
        data = row['src'].encode()
        raw = row['raw']
        words = struct.pack('<%dI' % len(raw), *raw)
        src.extend([f'pub fn test_cli_vnext_cases_scan_{i}() -> bool:',
                    f'  var words: FixedArray[u32, {max(1,len(raw))}]=fixed_new()',
                    f'  var stack: FixedArray[u32, {len(data)+1}]=fixed_new()',
                    f'  return cli_vnext_scan(src: {lit(data)}, expected: {lit(words)}, edit words: words.as_mut_slice(), edit stack: stack.as_mut_slice())'])
    (work/'replay.lsrk').write_text('\n'.join(src)+'\n')


def main():
    rows = harvest()
    Path('oracle/vectors.jsonl').write_text(''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows))
    stage(rows)
    verified = run(laser, 'verify', 'replay.lsrk', '--lean')
    assert ' Error line' not in verified
    approved, total = map(int, re.search(r'(\d+)/(\d+) sites Lean-certified', verified).groups())
    built = run(laser, 'build', 'replay.lsrk', '--lean', '--release', '--static-lib', 'libreplay.a', '--emit-abi', 'abi')
    print(built[:200])
    result = json.loads(run(laser, 'test', 'replay.lsrk', '--json'))
    assert result['ok'] and result['passed'] == len(rows)+1 and [e['status'] for e in result['entries']] == ['complete']
    ev = dict(exact3=os.environ['EXACT3_PIN'], laser=os.environ['K_PIN'], host=platform.platform(),
              rustc=run('rustc','--version').strip(), approved=approved, residual=total-approved,
              tests=result['passed'], commands=commands)
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')


if __name__ == '__main__':
    main()
