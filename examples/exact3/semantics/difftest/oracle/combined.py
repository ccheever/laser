"""Crate gate. Run independent checks even after a failure, then report all."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess as sp
import sys
import tempfile
from seams import stage_shared, probe_shared
import traceback

from assemble import assemble
from records import probe

def groups():
    with open('GROUPS.tsv') as f:
        table = csv.DictReader(f, delimiter='\t')
        assert table.fieldnames == ['group','paths','needs','ready','state']
        rows = list(table)
    seen = set()
    paths = set()
    for row in rows:
        assert None not in row and row['ready'] in ('yes','no'), row
        assert row['state'] in ('done','lead','open'), row
        name = row['group']
        assert name not in seen and re.fullmatch('[a-z0-9_]+', name)
        assert row['needs']=='-' or set(row['needs'].split(',')) <= seen, name
        seen.add(name)
        for path in row['paths'].split(','):
            assert path not in paths, path
            paths.add(path)
    assert len(paths)==41
    # Fixed assignments only. Readiness, state and dependency order may change.
    claims = sorted(f"{r['group']}\t{p}" for r in rows for p in r['paths'].split(','))
    assert hashlib.sha256('\n'.join(claims).encode()).hexdigest() == '4454d964ad51d668a451c6d90cb9e9c76d7044986f88783d46d6e3577257b445', 'published path moved'
    return rows

def units(group):
    root = Path(group)
    order = root/'order'
    if order.exists():
        names = [s.partition('#')[0].strip() for s in order.read_text().splitlines()]
        files = [root/name for name in names if name]
    else:
        files = sorted(root.glob('*.lsrk'))
    for path in files:
        assert path.resolve().is_relative_to(root.resolve()) and path.suffix=='.lsrk', path
    return files

def stage(dest, rows, result):
    lead = ['rng','state_path','census','mirror']
    source = assemble(dest,lead)
    stage_shared(dest)
    for module in Path('vendor/base').glob('*.lsrk'):
        shutil.copyfile(module,dest/module.name)
    order = ['vendor/plan/types.lsrk','vendor/engine/core/shared/style.lsrk',
             'vendor/engine/core/shared/journal.lsrk','vendor/engine/core/types.lsrk']
    order += [f'lead/{name}.lsrk' for name in lead]
    literal=Path('vendor/contract/cli/proof/literal.lsrk')
    order.append(str(literal))
    bodies = [source,literal.read_text()]
    modules = {}
    seen = {Path(p).read_bytes() for p in order}
    for row in rows:
        group = row['group']
        if group=='lead' or not Path(group).exists():
            continue
        if (Path(group)/'imports').exists():
            bodies.append((Path(group)/'imports').read_text())
        if group=='compare':
            # Incremental gate hashing uses private Base compression helpers.
            piece=Path('compare/digest_piece.lsrk')
            digest=Path('vendor/base/digest.lsrk')
            order.extend([str(digest),str(piece)])
            (dest/'digest.lsrk').write_bytes(digest.read_bytes()+b'\n'+piece.read_bytes())
            bodies.append('// digest.lsrk '+hashlib.sha256((dest/'digest.lsrk').read_bytes()).hexdigest())
        if group=='verification':
            # Unmodified private Exact Num helpers precede the consumer.
            for stem in 'records decimal writer digits text utf8 js'.split():
                path=Path('vendor/num',stem+'.lsrk')
                order.append(str(path))
                bodies.append(path.read_text())
        files = units(group)
        if not files and any(Path(group).rglob('*.lsrk')):
            raise ValueError(f'{group}/order needed for nested K sources')
        for path in files:
            data = path.read_bytes()
            if data in seen or data==(dest/'shared.lsrk').read_bytes():
                continue
            seen.add(data)
            order.append(str(path))
            bodies.append(data.decode())
    result['order'] = order
    # Provider bodies have been staged once. Preserve sibling imports, even
    # when separate units ask for different functions of the same provider.
    clean = []
    for body in bodies:
        for line in body.splitlines():
            match = re.fullmatch(r'from "([^"]+)" import (.+)',line)
            if not match:
                clean.append(line)
                continue
            name, names = match.groups()
            if not (dest/name).is_file():
                if Path(name).name in {Path(p).name for p in order}:
                    continue
                raise ValueError(f'unstaged sibling {name}')
            modules.setdefault(name,{}).update(dict.fromkeys(names.split('//')[0].replace(' ','').split(',')))
    shared = (dest/'shared.lsrk').read_text()
    used = set(re.findall(r'\bDt\w+', '\n'.join(line.split('//')[0] for line in clean)))
    for name in re.findall(r'^pub record (\w+):',shared,re.M):
        if name in used:
            modules['shared.lsrk'][name] = None
    header = [f'from "{file}" import '+', '.join(names) for file,names in modules.items()]
    root = dest/'combined.lsrk'
    root.write_text('\n'.join(header+clean)+'\n')
    result['source_sha256'] = hashlib.sha256(root.read_bytes()).hexdigest()
    return root

def joined(rows, result, *, probes=True):
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        dest = Path(tmp)
        if probes:
            result['imports'] = probe(dest)
            result['shared'] = probe_shared(dest)
        root = stage(dest, rows, result)
        for target, flags in [('native',['--static-lib',dest/'libcombined.a']),
                              ('wasm32',['--target=wasm32','-o',dest/'combined.wasm'])]:
            cmd = [os.environ['LASER'],'build',root,'--release','--lean',*flags,'--json']
            proc = sp.run(cmd, stdout=sp.PIPE)
            if proc.returncode:
                raise RuntimeError(f'{target} build exited {proc.returncode}\n{proc.stdout.decode(errors="replace")}')
            obj = json.loads(proc.stdout)
            if not obj['ok'] or obj['verification_mode'] != 'lean4' or not flags[-1].stat().st_size:
                raise RuntimeError(f'{target} build did not produce a Lean-checked artifact')
            result[target] = dict(approved=obj['lean_approved'],residual=obj['lean_total']-obj['lean_approved'])
            print(target, result[target], flush=True)

def aggregate(rows):
    with open('aggregate.csv') as f:
        base = csv.DictReader(f)
        columns = base.fieldnames
        paths = {r['rust_path']:r for r in base}
    owners = {p:r for r in rows for p in r['paths'].split(',')}
    assert owners.keys()==paths.keys()
    for p,r in paths.items():
        group = owners[p]
        assert int(r['rust_lines'])==len((Path(os.environ['RUST_TREE'])/p).read_bytes().splitlines()), p
        r.update(status='untouched',rung='0',k_paths='',notes=f"{group['state'].capitalize()} group {group['group']}.")
    for group in rows:
        name = group['group']
        file = Path('coverage.csv') if name=='lead' else Path(name,'coverage.csv')
        if not file.exists():
            continue
        with file.open() as f:
            data = csv.DictReader(f)
            assert data.fieldnames == columns, file
            for r in data:
                p = r['rust_path']
                assert owners[p]==group and r['rust_lines']==paths[p]['rust_lines'], p
                assert r['kind']==paths[p]['kind'] and 0<=int(r['rung'])<=4, p
                if int(r['rung']) >= int(paths[p]['rung']):
                    paths[p] = r
    with open('aggregate.csv','w') as f:
        out = csv.DictWriter(f, fieldnames=columns,lineterminator='\n')
        out.writeheader()
        out.writerows(paths.values())

def main(mode):
    rows = groups()
    if mode == 'build':
        for row in rows:
            name = row['group']
            if name != 'lead' and row['state'] != 'open' and not units(name):
                raise ValueError(f'no production K files for {name}')
        joined(rows, {}, probes=False)
        return 0
    result = dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],
                  host=platform.platform(),checks={})
    try:
        joined(rows,result)
        result['checks']['joined'] = 0
    except Exception:
        traceback.print_exc()
        result['checks']['joined'] = 1
    if mode and mode not in ('k','joined'):
        assert mode in [r['group'] for r in rows] and Path(mode,'check.sh').is_file()
        result['checks'][mode] = sp.run(['bash','./check.sh'],cwd=mode).returncode
        result['checks']['integration'] = sp.run([sys.executable,'-B','oracle/check.py','integration',mode]).returncode
        aggregate(rows)
        print(result['checks'], flush=True)
        return int(any(result['checks'].values()))
    if mode != 'joined':
        for sample in ['category_sample','record_sample','driver_sample','trial_sample','digest_sample']:
            result['checks'][sample] = sp.run([sys.executable, '-B', f'oracle/{sample}.py']).returncode
        # Exercise independent groups before the expensive crate integration.
        for row in sorted(rows,key=lambda row:row['group']=='lead'):
            name = row['group']
            if name=='lead':
                cmd = [sys.executable,'-B','oracle/check.py'] + ([mode] if mode else [])
            elif mode=='k' and Path(name,'check.sh').is_file():
                cmd = ['bash','./check.sh','k']
            elif mode=='k' or not Path(name).is_dir():
                continue
            elif not Path(name,'check.sh').is_file():
                print(f'{name}/check.sh missing', file=sys.stderr)
                result['checks'][name] = 1
                continue
            else:
                cmd = ['bash','./check.sh']
            print('Checking', name, flush=True)
            result['checks'][name] = sp.run(cmd,cwd=None if name=='lead' else name).returncode
    if mode=='joined':
        (Path(os.environ['TMPDIR'])/'dt-joined.json').write_text(json.dumps(result,indent=2)+'\n')
    if mode=='k':
        (Path(os.environ['TMPDIR'])/'dt-portable.json').write_text(json.dumps(result,indent=2)+'\n')
    if not mode:
        try:
            aggregate(rows)
        except Exception:
            traceback.print_exc()
            result['checks']['aggregate'] = 1
        Path('combined.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result['checks'], flush=True)
    return int(any(result['checks'].values()))

if __name__=='__main__':
    sys.exit(main(*sys.argv[1:]) if len(sys.argv)>1 else main(''))
