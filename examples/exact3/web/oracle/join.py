"""Assemble the public web API in dependency order. Keep shared imports."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
from owners import inputs, order as order_files, record_helpers


def sources(group):
    folder = Path(group)
    order = folder/'order'
    if not order.is_file():
        return order_files(group, sorted(folder.glob('*.lsrk')))
    paths = []
    for line in order.read_text().splitlines():
        name = line.partition('#')[0].strip()
        if name:
            path = folder/name
            if (not path.resolve().is_relative_to(folder.resolve()) or
                    path.suffix != '.lsrk' or path in paths or not path.is_file()):
                raise ValueError(f'{order}: bad or duplicate path {name}')
            paths.append(path)
    return paths


def assemble(groups, dest, log):
    local = inputs(groups,[path for group in groups for path in sources(group)])
    # When a dependency must be joined for a private definition or an
    # effects proof, also join its importers. Otherwise the module loader
    # emits a second copy of the same native exports (e.g. JSON -> text).
    vendors = defaultdict(list)
    for folder in [Path('vendor'), *(Path(g)/'vendor' for g in groups)]:
        for path in sorted(folder.rglob('*.lsrk')):
            if path not in local and not (path.parts[0]=='records' and 'base' not in path.parts):
                vendors[path.name].append(path)
    digests = set()
    joined = []
    for path in local:
        if 'vendor' in path.parts:
            digest = hashlib.sha256(path.read_bytes()).digest()
            if digest in digests:
                continue
            digests.add(digest)
        joined.append(path)
    local = joined
    staged = {path.name for path in local}
    while True:
        importers = []
        for name, files in vendors.items():
            if name in staged:
                continue
            deps = set(re.findall(r'(?m)^from "([^"]+)" import ', files[0].read_text()))
            if deps.intersection(staged-{'types.lsrk'}):
                if len({file.read_bytes() for file in files}) != 1:
                    raise ValueError(f'conflicting {name} vendors: {files}')
                importers.append(files[0])
        if not importers:
            break
        staged.update(path.name for path in importers)
        local = importers+local
    origin = {}
    imports = defaultdict(dict)
    chunks = []
    # Detect even duplicate private constants before the compiler can silently
    # select the wrong one. Generated tests live outside the production unit.
    helpers = record_helpers() if 'records' in groups else []
    for path, content in helpers+[(p,p.read_text()) for p in local]:
        body = []
        for line in content.splitlines():
            match = re.fullmatch(r'from "([^"]+)" import (.+)', line)
            if match:
                file, names = match.groups()
                for name in names.partition('//')[0].split(','):
                    imports[file][name.strip()] = path
                continue
            decl = re.match(r'^(?:pub )?(?:fn|const|record|sum|owner|enum|type) (\w+)', line)
            if decl:
                sym = decl[1]
                if sym in origin:
                    raise ValueError(f'{path}: duplicate {sym} also defined in {origin[sym]}')
                origin[sym] = path
            body.append(line)
        chunks.append('\n'.join(body))
    shutil.copyfile('types.lsrk', dest/'types.lsrk')
    def vendor(name):
        if not re.fullmatch(r'[\w.-]+\.lsrk', name):
            raise ValueError(f'expected sibling import, found {name}')
        out = dest/name
        if out.exists():
            return
        files = vendors[name]
        if not files:
            raise ValueError(f'no vendor file for {name}')
        if len({file.read_bytes() for file in files}) != 1:
            raise ValueError(f'conflicting {name} vendors: {files}')
        shutil.copyfile(files[0], out)
        for dep in re.findall(r'(?m)^from "([^"]+)" import ', out.read_text()):
            vendor(dep)
    # Some earlier group checks concatenate the private unit and refer
    # to Web types without imports. Resolve them against one frozen file.
    tokens = set(re.findall(r'\bWeb\w+\b', '\n'.join(chunks)))
    for name in re.findall(r'(?m)^pub record (Web\w+):',Path('types.lsrk').read_text()):
        if name in tokens:
            imports['types.lsrk'][name] = Path('types.lsrk')
    if 'chunks' in groups:
        imports['digest.lsrk']['base_sha256'] = Path('chunks')
    header = []
    staged = {path.name for path in local}
    for file, names in imports.items():
        if file != 'types.lsrk' and (file in staged or (file not in vendors and names.keys() <= origin.keys())):
            for name, consumer in names.items():
                if name not in origin:
                    raise ValueError(f'{consumer}: missing {name} from {file}')
            continue
        vendor(file)
        header.append(f'from "{file}" import '+', '.join(names))
    src = dest/'webjoined.lsrk'
    body = '\n'.join(header+chunks)+'\n'
    src.write_text(re.sub(r'^\t+',lambda m:'  '*len(m[0]),body,flags=re.M))
    log['sources'] = list(dict.fromkeys(str(p) for p in [*(h[0] for h in helpers), *local]))
    log['sha256'] = {p.name: hashlib.sha256(p.read_bytes()).hexdigest()
                     for p in sorted(dest.glob('*.lsrk'))}
    return src


def build(groups, work, log):
    dest = work/'joined'
    if dest.exists():
        shutil.rmtree(dest)
    dest.mkdir()
    src = assemble(groups, dest, log)
    laser = os.environ['LASER']
    for target in ['native64', 'wasm32']:
        result = json.loads(subprocess.check_output(
            [laser, 'verify', src, '--target='+target, '--lean', '--json']))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode'] == 'lean4'
        args = (['--static-lib', dest/'libwebjoined.a', '--emit-abi', dest] if target == 'native64'
                else ['--target=wasm32', '-o', dest/'webjoined.wasm'])
        out = subprocess.check_output([laser, 'build', src, '--release', '--lean', *args], text=True)
        a, t = map(int, re.search(r'(?:LEAN |^  )(\d+)/(\d+)(?: CheckIr sites approved by Lean|\)|,)', out,re.M).groups())
        log[target] = dict(approved=a, residual=t-a)
        print(target, log[target], flush=True)
    log['public_functions'] = exports(groups, dest)
    log['embed'] = json.loads(subprocess.check_output(['node', 'oracle/wasm.mjs', dest/'webjoined.wasm']))
    print('joined', log['sources'], log['embed'], flush=True)


def exports(groups, dest):
    """Check that the complete web API, including record users, survived."""
    native = subprocess.check_output(['nm', '-g', dest/'libwebjoined.a'], text=True)
    symbols = set(re.findall(r'\bT _?(laser_web_\w+)', native))
    script = """
        const binary = require('fs').readFileSync(process.argv[1])
        const names = WebAssembly.Module.exports(new WebAssembly.Module(binary))
        console.log(JSON.stringify(names.filter(x=>x.kind=='function').map(x=>x.name)))
    """
    wasm = set(json.loads(subprocess.check_output(['node','-e',script,dest/'webjoined.wasm'])))
    counts = {}
    for group in groups:
        body = '\n'.join(p.read_text() for p in sources(group) if 'vendor' not in p.parts)
        names = set('laser_'+n for n in re.findall(r'(?m)^pub fn (web_\w+)',body))
        if names-symbols or names-wasm:
            raise ValueError(f'{group}: missing native {sorted(names-symbols)}, wasm {sorted(names-wasm)}')
        counts[group] = len(names)
    return counts
