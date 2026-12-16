"""Build the production join once and exercise each available group in plan order."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
laser = os.environ['LASER']


def manifest():
    with (root/'GROUPS.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    assert list(rows[0]) == ['group','paths','needs','ready','state']
    with (root/'inventory.csv').open() as f:
        inventory = {r['rust_path']: r for r in csv.DictReader(f)}
    paths = {k: int(r['rust_lines']) for k, r in inventory.items()}
    claimed = {}
    seen, groups = set(), set()
    assert len(paths) == 128 and sum(paths.values()) == 41416
    for row in rows:
        group = row['group']
        assert re.fullmatch(r'[a-z0-9_]+',group) and group not in groups
        assert row['ready'] in ['yes','no'] and row['state'] in ['done','lead','open']
        assert row['needs']=='-' or set(row['needs'].split(',')) <= groups, group
        owned = row['paths'].split(',')
        assert len(set(owned))==len(owned) and not seen.intersection(owned)
        assert 800 <= sum(paths[p] for p in owned) <= 6000, group
        assert all(inventory[p]['group']==group for p in owned)
        ledger = root/'coverage.csv' if group=='schedule' else root/group/'coverage.csv'
        if ledger.exists():
            with ledger.open() as f:
                for claim in csv.DictReader(f):
                    path = claim['rust_path']
                    assert path in owned and path not in claimed, (ledger, path)
                    # The frozen inventory counts the terminal row. A lane
                    # using wc -l records delimiters instead. Validate both
                    # against the reference when running the test harness.
                    total = paths[path]
                    if os.getenv('RUST_TREE') and 'build' not in sys.argv:
                        raw = (Path(os.environ['RUST_TREE'])/path).read_bytes()
                        assert raw.count(b'\n') + 1 == total, path
                    allowed = (total-1,total) if group in ('keys','values') else (total,)
                    assert int(claim['rust_lines']) in allowed, path
                    rung = int(claim['rung'])
                    assert 0 <= rung <= 4 and claim['kind']==inventory[path]['kind'], path
                    claimed[path] = rung
        groups.add(group)
        seen.update(owned)
    assert seen == set(paths)
    counts = {i: dict(src=0, test=0, lines=0) for i in range(5)}
    for path, item in inventory.items():
        bucket = counts[claimed.get(path,0)]
        bucket[item['kind']] += 1
        bucket['lines'] += paths[path]
    return [r['group'] for r in rows], counts


def sources(directory):
    for filename in ('sources.order','join'):
        spec = directory/filename
        if not spec.is_file():
            continue
        for line in spec.read_text().splitlines():
            for name in line.split('#')[0].split():
                unit = (directory/name).resolve()
                assert unit.is_relative_to(directory) and unit.suffix=='.lsrk' and unit.is_file(), name
                yield unit
        return
    for unit in sorted(directory.glob('*.lsrk')):
        if not re.search('(^test_|_test$|^tests$|^replay$)',unit.stem):
            yield unit


def linked_source(path):
    source = path.read_text()
    # Arena loans stay internal to the module graph. Flattening that graph
    # into a single host entry must keep the same visibility boundary.
    if path.parent.name=='shared':
        source = re.sub(r'^pub fn (?=\w+\([^\n]*: Arena\[)', 'fn ', source, flags=re.M)
    return source


def join(groups):
    units = [root/'types.lsrk', *sources(root/'shared')]
    for group in groups:
        directory = root/group
        notes = directory/'NOTES.md'
        if notes.exists() and '## For the lead' in notes.read_text():
            print('Read', notes.relative_to(root))
        units.extend(sources(directory))
    symbols, imports, pieces, ranges = {}, set(), [], {}
    first = 1
    for path in units:
        unit = str(path.relative_to(root))
        code = linked_source(path)
        if unit=='producer/pipeline.lsrk':
            # Exactly the mesh provider's registration guard. The seeded
            # model-limit case stops here, before constructing a renderer.
            code=(root/'vendor/game/mesh/model.lsrk').read_text().split('@export_abi\npub fn gmsh_model(')[0]+code
        if unit=='assets/layers.lsrk':
            from providers import gpu_rows
            code=gpu_rows()+code
        if unit=='keys/keys.lsrk':
            from providers import key_data
            code=key_data()+code
        if unit=='values/refusal.lsrk':
            from providers import receipts
            code=receipts()+code
        if unit=='storage/index.lsrk':
            from providers import index_data
            code = index_data()+code
        if unit=='storage/endpoints.lsrk':
            from providers import pose_math
            code = pose_math((root/'spatial/sources.order').exists(),(root/'records/sources.order').exists())+code
        for name in re.findall(r'^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)',code,re.M):
            if name in symbols:
                raise ValueError(f'{unit} duplicates {name} from {symbols[name]}')
            symbols[name] = unit
        def resolve(m):
            imports.update(x.strip() for x in m[1].split(','))
            return ''
        code = re.sub(r'^from "[^"]+" import ([^\n]+)$', resolve, code, flags=re.M)
        code = code.rstrip()+'\n\n'
        assert unit not in ranges
        ranges[unit] = [first, first+code.count('\n')-2]
        first += code.count('\n')
        pieces.append(code)
    assert not imports-set(symbols), f'unresolved imports {imports-set(symbols)}'
    text = ''.join(pieces)
    (work/'joined.lsrk').write_text(text)
    (work/'locations.json').write_text(json.dumps(ranges,indent=2)+'\n')
    result = dict(sources=list(ranges), sha256=hashlib.sha256(text.encode()).hexdigest())
    print('Production join', *ranges, flush=True)
    for target in ('native64','wasm32'):
        cmd = [laser,'verify','joined.lsrk','--lean','--target='+target,'--json']
        p = subprocess.run(cmd,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/(target+'.json')).write_text(p.stdout)
        if p.returncode:
            raise ValueError(p.stdout[:1800])
        stats = json.loads(p.stdout)
        assert stats['ok'] and stats['lean_certify_ok'], p.stdout[:1800]
        result[target] = {k:stats[k] for k in ('verified_fns','lean_approved_sites','lean_total_sites')}
        residuals = Counter(r['fn'] for r in stats['lean_residuals'])
        result[target]['residual_sites'] = sum(residuals.values())
        result[target]['residuals_by_function'] = dict(sorted(residuals.items()))
        print(target, 'Lean', stats['lean_approved_sites'], 'of', stats['lean_total_sites'],
              'residuals', sum(residuals.values()), flush=True)
        args = ['--emit-abi','joined-abi','--static-lib','libjoined.a'] if target=='native64' else ['-o','joined.wasm']
        subprocess.run([laser,'build','joined.lsrk','--release','--lean','--target='+target,*args],
                       check=True,cwd=work)
    return result


def main():
    groups, counts = manifest()
    failures = []
    checks = []
    try:
        result = join(groups)
    except (ValueError, AssertionError, OSError, subprocess.CalledProcessError) as error:
        print('Joined build failed',error,file=sys.stderr)
        failures.append('joined')
        result = {}
    if mode == 'check':
        # Some group checks rewrite their own evidence. Run in a disposable
        # copy with the same parent schema so the group stays the only writer.
        staged = work/'examples/exact3/game/render-core'
        available = [g for g in groups if (root/g/'check.sh').is_file()]
        if available:
            shutil.copytree(root,staged)
        for group in available:
            print('Checking',group,flush=True)
            log = work/(group+'.log')
            with log.open('w') as out:
                p = subprocess.run(['bash','check.sh'],cwd=staged/group,stdout=out,stderr=subprocess.STDOUT,
                                   env=dict(os.environ,RC_JOIN_CHECK='1'))
            print('\n'.join(log.read_text(errors='replace').splitlines()[-12:]))
            if p.returncode:
                failures.append(group)
            else:
                if group == 'keys':
                    # The keys audit writes into a second private checkout.
                    # Take its fresh run, never a cached report from the tree.
                    logs = log.read_text().splitlines()
                    [receipt] = [Path(s.removeprefix('Evidence in ')).resolve()
                                 for s in logs if s.startswith('Evidence in ')]
                    target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
                    assert receipt.is_relative_to(target) and receipt.name == 'evidence.json'
                    assert receipt.parent.name == group and receipt.parent.parent.name == 'render-core'
                    shutil.copyfile(receipt,staged/group/'evidence.json')
                checks.append(group)
    result['group_checks'] = checks
    result['coverage_by_rung'] = counts
    result['schema'] = json.loads((work/'imports.json').read_text())
    (work/'joined.json').write_text(json.dumps(result,indent=2)+'\n')
    if failures:
        raise SystemExit('Combined failures: '+', '.join(failures))


if __name__=='__main__':
    work = Path(sys.argv[1])
    mode = sys.argv[2]
    main()
