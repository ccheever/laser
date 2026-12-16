"""Assemble the CLI groups in published order and test the shared ABI."""
import csv
from contextlib import contextmanager
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]


def groups(root=root):
    with (root / 'GROUPS.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    seen = set()
    for row in rows:
        name = row['group']
        missing = set(row['needs'].split(',')) - {'-'} - seen
        if name in seen or missing:
            raise ValueError(f'Invalid GROUPS.tsv order for {name}, already read {sorted(seen)}')
        seen.add(name)
    # A leaf such as process can disappear without breaking any dependency.
    landed = {p.parent.name for p in root.glob('*/join.list')} - {'op', 'governs'}
    if landed - seen:
        raise ValueError(f'CLI groups missing from GROUPS.tsv: {sorted(landed - seen)}')
    return rows


def order(group):
    if group.name == 'manual':
        return [group/(p+'.lsrk') for p in ('grammar','words','spec','help','reference')]
    for name in ('join.list', 'order'):
        manifest = group/name
        if manifest.exists():
            return [group/s for s in map(str.strip,manifest.read_text().splitlines())
                    if s and not s.startswith('#')]
    return sorted(p for p in group.glob('*.lsrk')
                  if not p.stem.startswith(('test','check')))


def stitch(work, rows, root=root):
    # One location per source identity, even when two groups vendor it.
    pending = []
    paths = {}
    imports = {}
    bodies = []
    schema=root/'admission/vendor/schema'
    containment=root/'release/vendor/containment'
    push=containment.is_dir() and any(r['group']=='release' for r in rows)
    seen_schema=False
    for item in rows:
        folder = root/item['group']
        files = order(folder)
        if not files:
            pending.append(folder.name)
            continue
        if item['group']=='dev':
            from module_schema import select
            for provider in ('contract_surface','location','apple/devices'):
                source=folder/'vendor'/provider
                if not source.is_dir(): continue
                modules,functions=select(source)
                for path in modules:
                    paths[path.resolve()]=None
                bodies.append(functions)
        if item['group']=='release' and (folder/'vendor/toolchain').is_dir():
            from module_schema import select
            for provider in ['toolchain','storage','providers','evolution','stamp']:
                directory=folder/'vendor'/provider
                if not directory.is_dir(): continue
                modules,functions=select(directory)
                for path in modules:
                    paths[path.resolve()]=None
                bodies.append(functions)
        if (item['group']=='admission' or (item['group']=='release' and push)) and schema.is_dir() and not seen_schema:
            from module_schema import select
            modules,functions=select(schema,containment if push else None)
            for path in modules:
                paths[path.resolve()]=None
            bodies.append(functions)
            seen_schema=True
        if item['group']=='admission' and (folder/'vendor/schema').is_dir():
            from module_schema import select
            for provider in ['keys','bytecode','session']:
                directory=folder/'vendor'/provider
                if not directory.is_dir(): continue
                if provider=='session':
                    src=directory/'shared.lsrk'
                    paths[src.resolve()]=None
                    shutil.copyfile(src,work/'contract_cli.lsrk')
                if provider=='bytecode':
                    src=directory/'types.lsrk'
                    paths[src.resolve()]=None
                    shutil.copyfile(src,work/'cp_types.lsrk')
                modules,functions=select(directory)
                for path in modules:
                    paths[path.resolve()]=None
                bodies.append(functions)
        for path in files:
            location = path.resolve()
            if location in paths:
                continue
            paths[location] = None
            text = path.read_text()
            if path.name == 'shared.lsrk':
                assert text == (root/'shared.lsrk').read_text(), path
                continue
            lines = []
            for line in text.splitlines():
                match = re.fullmatch(r'from "([^"]+)" import (.+)', line)
                if match:
                    imports.setdefault(match[1],{}).update(dict.fromkeys(match[2].split(', ')))
                else:
                    lines.append(line)
            bodies.append('\n'.join(lines))
    if any(row['group']=='fix' for row in rows) and not any('fn ms_debug(' in body for body in bodies):
        from module_schema import select
        modules,functions=select(schema,debug_only=True)
        for path in modules:
            paths[path.resolve()]=None
        bodies.append(functions)
    for path in [root/'shared.lsrk', *(root/'vendor/base').glob('*.lsrk')]:
        shutil.copy(path, work/path.name)
    for path in sorted((root/'shared').glob('*.lsrk')):
        if path.name in imports:
            paths[path.resolve()]=None
            shutil.copyfile(path,work/path.name)
    for row in rows:
        if row['group'] not in ('catalog','dev'): continue
        for path in (root/row['group']/'vendor/base').glob('*.lsrk'):
            dest=work/path.name
            if dest.exists():
                assert dest.read_bytes()==path.read_bytes(),path
            else:
                shutil.copy(path,dest)
    for path in (root/row['group']/'imports' for row in rows):
        if path.exists():
            for line in path.read_text().splitlines():
                mod, *names=line.split()
                imports.setdefault(mod,{}).update(dict.fromkeys(names))
    from diag_reader import assemble
    assemble(root,work)
    headers = ['from "'+mod+'" import '+', '.join(names) for mod,names in imports.items()]
    (work/'joined.lsrk').write_text('\n'.join(headers+bodies)+'\n')
    return [str(p.relative_to(root)) for p in paths],pending


def native_exports(work):
    # The archive includes imported modules and implicit exports as well
    # as @export_abi declarations in joined.lsrk. Use the compiler's ABI.
    abi = work / 'abi'
    declarations = re.compile(r'^uint32_t (laser_\w+)\(', re.M)
    headers = {h.name: declarations.findall(h.read_text())
               for h in abi.glob('*.h') if h.name != 'laser_rt.h'}
    if not headers.get('joined.h'):
        raise RuntimeError('missing joined native ABI')
    return sorted({name for names in headers.values() for name in names})


def verify_wasm_exports(artifact, expected):
    # Inspect the linked module without instantiating it or running any K.
    inspect = """
        const mod = new WebAssembly.Module(require('fs').readFileSync(process.argv[1]))
        const functions = WebAssembly.Module.exports(mod).filter(e => e.kind === 'function')
        console.log(JSON.stringify(functions.map(e => e.name)))
    """
    actual = json.loads(subprocess.check_output(['node', '-e', inspect, artifact], text=True))
    missing = set(expected) - set(actual)
    if missing:
        raise RuntimeError(f'joined wasm32 missing {len(missing)} exports: {sorted(missing)[:5]}')


def build_target(work, target, flags):
    command=[os.environ['LASER'],'build','joined.lsrk','--release','--lean',*flags,'--json']
    run=subprocess.run(command,cwd=work,text=True,capture_output=True)
    if run.returncode:
        print(run.stdout[:3000],run.stderr[:1500],file=sys.stderr)
        raise RuntimeError('joined '+target+' build failed')
    data=json.loads(run.stdout)
    if not data['ok'] or data['verification_mode']!='lean4' or data.get('omitted'):
        raise RuntimeError('incomplete joined '+target+' Lean build')
    artifact = work / ('libjoined.a' if target == 'native' else 'joined.wasm')
    if not artifact.is_file() or not artifact.stat().st_size:
        raise RuntimeError('missing joined '+target+' output: '+artifact.name)
    return dict(approved=data['lean_approved'], residual=data['lean_total']-data['lean_approved'],
                command=['$LASER', *command[1:]])


def build(work,rows,source=root):
    files, pending = stitch(work,rows,source)
    if pending or not files:
        raise RuntimeError('incomplete CLI join, missing sources for ' + ', '.join(pending or ['all groups']))
    # An export used only by the host can disappear without a linker error.
    # Group manifests must include every CLI entry point in their directory.
    included = set(files)
    for row in rows:
        for path in sorted((source / row['group']).glob('*.lsrk')):
            relative = str(path.relative_to(source))
            if relative not in included and re.search(r'^@export_abi\b', path.read_text(), re.M):
                raise RuntimeError('CLI export missing from join: ' + relative)
    native = build_target(work, 'native', ['--emit-abi', 'abi', '--static-lib', 'libjoined.a'])
    exports = native_exports(work)
    # An unreferenced host entry point is dead code to the Wasm linker.
    flags = ['--target=wasm32']
    for name in exports:
        flags.extend(['--wasm-export', name])
    flags.extend(['--wasm-ld-arg', '-z', '--wasm-ld-arg', 'stack-size=2097152'])
    wasm = build_target(work, 'wasm32', flags)
    verify_wasm_exports(work / 'joined.wasm', exports)
    return dict(sources=files, pending=pending, exports=len(exports), native=native, wasm32=wasm)


def inputs(folder):
    # A later group revision may already have newer evidence.
    return {p.relative_to(folder):p.read_bytes() for p in folder.rglob('*')
            if p.is_file() and p.suffix in ('.lsrk','.py','.rs','.mjs','.sh','.jsonl','.bin')}


@contextmanager
def group_inputs(overlay, group):
    """Expose the same TOML snapshot as three inputs to the release check."""
    catalog = overlay / 'catalog'
    toml = catalog / 'vendor/toml'
    base = catalog / 'vendor/base'
    if group != 'release' or not toml.is_dir() or (base / 'diagnostic.lsrk').exists():
        yield
        return

    # The catalog now concatenates all three files. Release compares each
    # original byte stream to its producer before running the K checks.
    reader = base / 'dg_reader.lsrk'
    manifest = catalog / 'imports'
    combined = reader.read_bytes()
    imports = manifest.read_text()
    parts = [(toml / (name+'.lsrk')).read_bytes()
             for name in ('reader', 'position', 'diagnostic')]
    if combined != b'\n'.join(parts):
        raise ValueError('catalog TOML assembly differs from its three inputs')
    position = base / 'position.lsrk'
    diagnostic = base / 'diagnostic.lsrk'
    if position.exists():
        raise ValueError('unexpected partial TOML layout')
    try:
        reader.write_bytes(parts[0])
        position.write_bytes(parts[1])
        diagnostic.write_bytes(parts[2])
        manifest.write_text(imports.replace(' base_toml_write ', '\ndiagnostic.lsrk base_toml_write '))
        yield
    finally:
        reader.write_bytes(combined)
        manifest.write_text(imports)
        position.unlink(missing_ok=True)
        diagnostic.unlink(missing_ok=True)


def main(mode):
    rows=groups()
    if mode=='build':
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR'],prefix='joined_') as tmp:
            joined=build(Path(tmp),rows)
        print('Joined',len(rows),'groups,',len(joined['sources']),'sources,', joined['exports'], 'ABI exports')
        for target in ('native','wasm32'):
            result=joined[target]
            print(target,'Lean approved',result['approved'],'residual',result['residual'])
        return 0

    from records import probe
    report=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],groups={})
    ok=True
    work=Path(tempfile.mkdtemp(dir=os.environ['TMPDIR'],prefix='joined_'))
    report['shared']=probe(root,work/'shared')
    report['transfers']=probe(root/'shared',work/'transfers','cli_transfers.lsrk')
    sys.path.insert(0,str(root/'shared'))
    from check import check_shared
    report['seams']=check_shared(root,work/'seams')
    print('CLI shared modules',report['seams'],flush=True)
    overlay=work/'tree'/'examples'/'exact3'/'cli'
    for row in rows:
        group=row['group']
        if group=='manual' or mode=='join':
            continue
        # A check can outlive a merge. Resolve the group checks and
        # compile the joined library from the same private source tree.
        if not overlay.is_dir():
            shutil.copytree(root,overlay,ignore=shutil.ignore_patterns('.git','__pycache__'))
            for base, actual in [(overlay.parent,root.parent),(overlay.parents[2],root.parents[2])]:
                for child in actual.iterdir():
                    if child.is_dir() and not (base/child.name).exists() and child.name!='.git':
                        (base/child.name).symlink_to(child, target_is_directory=True)
        if not (overlay/group/'check.sh').is_file():
            continue
        args=['./check.sh']+(['k'] if mode=='k' else [])
        with group_inputs(overlay, group):
            run=subprocess.run(args,cwd=overlay/group)
        report['groups'][group]=dict(command=args,exit=run.returncode)
        ok &= run.returncode==0
        if mode=='all' and group in ('parse','catalog','fix','admission','release','launch','process','feedback','dev') and not run.returncode:
            # Read inherited checks in the private tree. Only refresh
            # evidence in directories still owned by this lane.
            evidence=overlay/group/'evidence.json'
            summary=json.loads(evidence.read_text())
            assert summary['compiler']==report['compiler'] and summary['exact3']==report['exact3']
            report['groups'][group]['tests']=summary['tests']['passed']
            report['groups'][group]['faults']=len(summary['mutations'])
            current=inputs(overlay/group)==inputs(root/group) and inputs(overlay/'shared')==inputs(root/'shared')
            report['groups'][group]['inputs_current']=current
            if current and row["state"] in ("lead", "done"):
                shutil.copyfile(evidence,root/group/'evidence.json')
    report['joined']=build(work,rows,overlay if overlay.is_dir() else root)
    print('Shared records:',report['shared']['tests'],'Joined:',report['joined'],flush=True)
    # Preserve the full-suite report when only checking the target join.
    (root/'joined-targets.json').write_text(json.dumps({
        k: report[k] for k in ('compiler','exact3','shared','transfers','seams','joined')
    },indent=2)+'\n')
    if mode=='all':
        (root/'joined.json').write_text(json.dumps(report,indent=2)+'\n')
    if ok:
        shutil.rmtree(work)
    else:
        print('Failed group work:',work,file=sys.stderr)
    return 0 if ok else 1


if __name__=='__main__':
    sys.exit(main(sys.argv[1]))
