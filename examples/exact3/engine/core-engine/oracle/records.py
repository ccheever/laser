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
    checks = types + 'from "read.lsrk" import ' + ', '.join('probe_' + k for k in layouts) + '\n'
    for name, row in layouts.items():
        args = []
        validate = []
        for i, (key, kind) in enumerate(row):
            base = {'u8':128,'u32':2147483648,'u64':4294967296,'i32':-2048,'i64':-4294967296}[kind]
            args.append(f"{key}:{base+i}")
            validate.append(f"v.{key}=={base+i}")
        create = f"\tlet v={name}({','.join(args)})\n"
        provider += f"\npub fn probe_{name}() -> bool:\n" + create + '\treturn ' + ' and '.join(validate) + '\n'
        checks += f"\n@export_abi\nfn test_ce_{name}() -> bool:\n" + create + '\treturn probe_' + name + '() and ' + ' and '.join(validate) + '\n'
    (root / 'read.lsrk').write_text(provider)
    (root / 'app.lsrk').write_text(checks)
    laser = os.environ['LASER']
    text = subprocess.check_output([laser, 'test', 'app.lsrk'], cwd=root, text=True, stderr=subprocess.STDOUT)
    assert f'{len(layouts)}/{len(layouts)} passed' in text, text[-1000:]
    print(text.strip(), flush=True)
    stats = dict(command='laser test app.lsrk', records=len(layouts),
                 fields=sum(map(len, layouts.values())), consumers=2)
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
    return stats


if __name__ == '__main__':
    dest = Path(os.environ["CARGO_TARGET_DIR"]) / 'core-engine/records'
    try:
        stats = probe(dest)
    except subprocess.CalledProcessError as e:
        print(e.stdout[:1200])
        raise
    print(json.dumps(stats, indent=2))
