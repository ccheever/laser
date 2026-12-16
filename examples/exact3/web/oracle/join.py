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


def is_vendor(path):
    # Copies of other crates' declarations: whole vendored modules, or the
    # mechanically selected closures some groups keep in linked/, joined/
    # or support/.
    parts = Path(path).parts
    return 'vendor' in parts or (len(parts) > 2 and parts[1] in ('linked', 'joined', 'support'))


def normal(block):
    """Compare declarations independently of comments, indentation style and trailing space."""
    lines = [re.sub(r'^\t+', lambda m: '  '*len(m[0]), line).rstrip() for line in block.splitlines()]
    return '\n'.join(line for line in lines if line and not line.lstrip().startswith('//'))


def declarations(content, path, imports):
    """Split a K source into top-level blocks. Comments and decorators at
    column zero belong to the declaration that follows them."""
    out = []
    pending = []
    current = None
    for line in content.splitlines():
        match = re.fullmatch(r'from "([^"]+)" import (.+)', line)
        if match:
            file, names = match.groups()
            for name in names.partition('//')[0].split(','):
                imports[file][name.strip()] = path
            continue
        decl = re.match(r'^(?:pub )?(?:fn|const|record|sum|owner|enum|type) (\w+)', line)
        if decl:
            if current is not None:
                out.append(current)
            current = (decl[1], pending+[line])
            pending = []
        elif line[:1] in ('\t', ' ') or (line == '' and current is not None and not pending):
            if current is not None:
                current[1].append(line)
            else:
                pending.append(line)
        else:
            if current is not None:
                out.append(current)
                current = None
            pending.append(line)
    if current is not None:
        out.append(current)
    if pending:
        out.append((None, pending))
    return [(sym, '\n'.join(lines)) for sym, lines in out]


def peers(groups, log):
    """Add the groups that own sibling files the given groups import
    (facts calls sanitize's script escape), so a partial join resolves
    them as the full join does."""
    groups = list(groups)
    owners = {}
    for folder in sorted(Path('.').iterdir()):
        if folder.is_dir() and folder.name not in ('oracle', 'vendor') and (
                (folder/'order').is_file() or any(folder.glob('*.lsrk'))):
            for path in sources(folder.name):
                if path.parent == folder:
                    owners.setdefault(path.name, folder.name)
    while True:
        have = {path.name for g in groups for path in sources(g)}
        have |= {path.name for g in ['.', *groups] for path in (Path(g)/'vendor').rglob('*.lsrk')}
        added = []
        for g in groups:
            for path in sources(g):
                for dep in re.findall(r'(?m)^from "([^"]+)" import ', path.read_text()):
                    owner = owners.get(dep)
                    if dep not in have and owner and owner not in groups+added:
                        added.append(owner)
        if not added:
            break
        log.setdefault('peer_groups', []).extend(added)
        groups += added
    return groups


def helpers_and(local, groups):
    helpers = record_helpers() if 'records' in groups else []
    return helpers+[(p, p.read_text()) for p in local]


def private_names(contents, modules, log):
    """Keep a joined module's private declarations private to it.

    A vendored file that is joined whole because it imports a joined
    dependency (routing's copy of route imports text.lsrk, which bindings
    joins) is a module of its own in its group's check: nothing outside it
    can name its private declarations. Another copy of the same dependency
    may be joined at a different version (bindings joins engine's
    core-eval, whose vendored route is older), so the same private name can
    have two bodies in one unit. Rename such a private declaration inside
    that one module, with every private declaration of the module that
    reaches it, under a tag of the module's bytes. Identical modules get
    the same tag and still share one copy. A public name with two bodies
    stays a conflict."""
    decls = {}
    for path, content in contents:
        decls[path] = declarations(content, path, defaultdict(dict))
    bodies = defaultdict(set)
    for path, blocks in decls.items():
        for sym, block in blocks:
            if sym is not None:
                bodies[sym].add(normal(block))
    out = []
    for path, content in contents:
        if path not in modules:
            out.append((path, content))
            continue
        private = {sym: block for sym, block in decls[path] if sym is not None and not re.search(
            r'(?m)^(?:pub |@export_abi)', block)}
        rename = {sym for sym, block in private.items() if len(bodies[sym]) > 1}
        while True:
            more = {sym for sym, block in private.items() if sym not in rename and rename and
                    re.search(r'\b(?:'+'|'.join(map(re.escape, rename))+r')\b', block)}
            if not more:
                break
            rename |= more
        if rename:
            tag = 'm'+hashlib.sha256(normal(content).encode()).hexdigest()[:8]
            content = re.sub(r'\b('+'|'.join(map(re.escape, sorted(rename)))+r')\b',
                             lambda m: m[1]+'_'+tag, content)
            log.setdefault('module_private_renames', {})[str(path)] = sorted(rename)
        out.append((path, content))
    return out


def assemble(groups, dest, log):
    groups = peers(groups, log)
    local = inputs(groups,[path for group in groups for path in sources(group)])
    # When a dependency must be joined for a private definition or an
    # effects proof, also join its importers. Otherwise the module loader
    # emits a second copy of the same native exports (e.g. JSON -> text).
    vendors = defaultdict(list)
    for folder in [Path('vendor'), *(Path(g)/'vendor' for g in groups)]:
        for path in sorted(folder.rglob('*.lsrk')):
            if path not in local and not (path.parts[0]=='records' and 'base' not in path.parts):
                vendors[path.name].append(path)
    # Shared files outside shared/order (file_map.lsrk) lend borrowed arenas,
    # which a Wasm root cannot export: they join as side modules, as
    # vendored modules do.
    for path in sorted(Path('shared').glob('*.lsrk')):
        if path not in local and 'tests' not in path.stem:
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
    modules = []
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
        modules.extend(importers)
        local = importers+local
    contents = private_names(helpers_and(local, groups), modules, log)
    origin = {}
    imports = defaultdict(dict)
    chunks = []
    # Detect even duplicate private constants before the compiler can silently
    # select the wrong one. Generated tests live outside the production unit.
    texts = {}
    conflicts = []
    dropped = log.setdefault('identical_vendor_declarations', 0)
    for path, content in contents:
        body = []
        for sym, block in declarations(content, path, imports):
            if sym is not None:
                same = normal(block)
                if sym in origin:
                    # Groups vendor whole modules or a selected copy of the
                    # same unchanged declarations. Keep one identical copy.
                    if texts[sym] == same and (is_vendor(path) or is_vendor(origin[sym])):
                        dropped += 1
                        continue
                    conflicts.append(f'{path}: {sym} differs from {origin[sym]}')
                    continue
                origin[sym] = path
                texts[sym] = same
            body.append(block)
        chunks.append('\n'.join(body))
    log['identical_vendor_declarations'] = dropped
    if conflicts:
        log['conflicts'] = conflicts
        raise ValueError(f'{len(conflicts)} conflicting declarations, first: {conflicts[0]}')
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
        # A name the unit already declares needs no side module, even when
        # an unrelated vendor file has the same basename (nodes stages
        # images' paths.lsrk as images.lsrk; images vendors contract's
        # images.lsrk).
        if file != 'types.lsrk' and (file in staged or names.keys() <= origin.keys()):
            for name, consumer in names.items():
                if name not in origin:
                    raise ValueError(f'{consumer}: missing {name} from {file}')
            continue
        vendor(file)
        header.append(f'from "{file}" import '+', '.join(names))
    src = dest/'webjoined.lsrk'
    body = '\n'.join(header+chunks)+'\n'
    src.write_text(re.sub(r'^\t+',lambda m:'  '*len(m[0]),body,flags=re.M))
    log['sources'] = list(dict.fromkeys(str(p) for p, _ in contents))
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
