"""Compile two independent users of every frozen public layout."""
import os
from pathlib import Path
import shutil
import subprocess
import json


def fields():
    names = {}
    for line in Path('types.lsrk').read_text().splitlines():
        if not line.strip() or line.startswith('//'):
            continue
        if line.startswith("pub record "):
            key = line.split()[2].rstrip(':')
            assert key not in names
            names[key] = []
        else:
            field, kind = line.strip().split(': ')
            assert kind in ('u8', 'u32', 'u64', 'i32', 'i64')
            names[key].append((field, kind))
    return names


def probe(root):
    root.mkdir(exist_ok=True, parents=True)
    shutil.copy('types.lsrk', root)
    layouts = fields()
    types = 'from "types.lsrk" import ' + ', '.join(layouts) + '\n'
    provider = types
    funcs = [fn + k for k in layouts for fn in ('probe_', 'echo_', 'append_', 'put_')]
    checks = types + 'from "read.lsrk" import ' + ', '.join(funcs) + '\n'
    for name, row in layouts.items():
        args = []
        validate = []
        for i, (key, kind) in enumerate(row):
            base = {'u8':128,'u32':2147483648,'u64':4294967296,'i32':-2048,'i64':-4294967296}[kind]
            args.append(f"{key}:{base+i}")
            validate.append(f"v.{key}=={base+i}")
        create = f"\tlet v={name}({','.join(args)})\n"
        provider += f"\npub fn probe_{name}(v: {name}) -> bool:\n\treturn " + ' and '.join(validate) + '\n'
        provider += f"\npub fn echo_{name}(v: {name}) -> {name}:\n\treturn v\n"
        provider += f"\npub fn append_{name}(edit rows: Arena[{name}], v: {name}) -> bool:\n\treturn rows.push(v)\n"
        provider += f"\npub fn put_{name}(edit rows: Slice[{name}], v: {name}) -> bool:\n"
        provider += "\tif rows.len!=2: return false\n\trows[1]=v\n\treturn true\n"
        checks += f"\n@export_abi\nfn test_ce_{name}() -> bool:\n" + create
        checks += f'\tlet echoed=echo_{name}(v)\n\tif not probe_{name}(echoed): return false\n'
        checks += f'\tvar pair: FixedArray[{name},2]=fixed_new()\n'
        checks += f'\tif not put_{name}(edit rows:pair.as_mut_slice(),v:echoed): return false\n'
        checks += f'\tif not probe_{name}(pair[1]) or probe_{name}(pair[0]): return false\n'
        checks += f'\tvar rows: Arena[{name}]=arena_new(0)\n'
        checks += f'\tif not append_{name}(edit rows:,v:echoed): return false\n'
        checks += f'\tif rows.len!=1: return false\n\tlet back=rows.at(0)\n\treturn probe_{name}(v) and '
        checks += ' and '.join(item.replace('v.', 'back.') for item in validate) + '\n'
    (root / 'read.lsrk').write_text(provider)
    (root / 'app.lsrk').write_text(checks)
    laser = os.environ['LASER']
    text = subprocess.check_output([laser, 'test', 'app.lsrk'], cwd=root, text=True, stderr=subprocess.STDOUT)
    assert f'{len(layouts)}/{len(layouts)} passed' in text, text[-1000:]
    print(text.strip(), flush=True)
    stats = dict(command='laser test app.lsrk', records=len(layouts),
                 fields=sum(map(len, layouts.values())), consumers=2, borrowed_arenas=len(layouts),
                 borrowed_fixed_arrays=len(layouts))
    flags = ['build', 'app.lsrk', '--release', '--lean', '--emit-abi', 'abi', '--static-lib', 'abi/libapp.a']
    result = subprocess.check_output([laser, *flags], cwd=root, text=True, stderr=subprocess.STDOUT)
    assert (root / 'abi/libapp.a').stat().st_size and 'LEAN' in result
    stats["native"] = dict(command=' '.join(['laser', *flags]), log=result.splitlines()[0])
    for arch in ['native64','wasm32']:
        cmd = [laser, 'build', 'app.lsrk', '--lean', '--release', '--target=' + arch]
        if arch=='wasm32':
            cmd += ['-o', 'app.wasm']
        else:
            cmd += ['--emit-abi', 'abi', '--static-lib', 'abi/libapp.a']
        result = subprocess.run(cmd, cwd=root, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        stats[arch] = dict(command=' '.join(['laser', *cmd[1:]]), exit=result.returncode, output=result.stdout[:400].strip())
        assert result.returncode == 0 and 'LEAN' in result.stdout, result.stdout[-1600:]
    count = subprocess.check_output(['node', 'oracle/wasm_test.js', root / 'app.wasm'], text=True)
    stats['wasm32']['tests'] = int(count)
    assert int(count) == len(layouts)
    return stats


if __name__ == '__main__':
    dest = Path(os.environ["CARGO_TARGET_DIR"]) / 'core-engine/records'
    try:
        stats = probe(dest)
    except subprocess.CalledProcessError as e:
        print(e.stdout[:1200])
        raise
    print(json.dumps(stats, indent=2))
