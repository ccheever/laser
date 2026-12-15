"""Run independently landed checks, then certify one ordered corpus library."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from check import COMMANDS, OUT, SOURCES, build, join, layout, wasm
from records import probe
from vendor import check_base


def candidates(folder):
    manifest=folder/'join.txt'
    if manifest.is_file():
        for line in manifest.read_text().splitlines():
            relative=line.split('#',1)[0].strip()
            if not relative: continue
            path=folder/relative
            if not path.resolve().is_relative_to(folder.resolve()) or not path.is_file():
                raise ValueError(f'invalid entry in {manifest}: {relative}')
            yield path
        return
    for p in sorted(folder.rglob('*.lsrk')):
        if {'vendor','oracle','tests','fixtures','repro','target'} & set(p.parts): continue
        if p.stem=='tests' or p.stem.endswith('_test'): continue
        yield p


def coverage(groups):
    """Require one owner per path. Keep the pinned LOC even on partial rows."""
    scope={r['rust_path']:r for r in csv.DictReader(
        Path('scope.tsv').read_text().splitlines(),delimiter='\t')}
    claims={}
    for group in groups:
        name=group['group']
        source=Path('coverage.csv') if name=='frames' else Path(name)/'coverage.csv'
        if not source.is_file(): continue
        for row in csv.DictReader(source.read_text().splitlines()):
            path=row['rust_path']
            assert path in scope and int(row['rust_lines'])==int(scope[path]['rust_lines']),path
            rung=int(row['rung'])
            assert 0<=rung<=4
            rank=(rung,row['status'] in ('replayed','complete'))
            assert scope[path]['group']==name and row['kind']==scope[path]['kind'],(path,name)
            assert path not in claims,('duplicate coverage',path)
            claims[path]=(rank,row['status'],name)
        assert {p for p,v in claims.items() if v[2]==name}==set(group['paths'].split(',')),name
    by_rung={str(r):dict(files=0,lines=0) for r in range(5)}
    by_status={}
    for path,info in scope.items():
        rank,status,_=claims.get(path,((0,False),'untouched',info['group']))
        for counts in (by_rung[str(rank[0])],by_status.setdefault(status,dict(files=0,lines=0))):
            counts['files']+=1
            counts['lines']+=int(info['rust_lines'])
    return dict(scope=len(scope),claimed=len(claims),rungs=by_rung,status=by_status)


def main():
    mode=sys.argv[1:] or ['full']
    groups=list(csv.DictReader(Path('GROUPS.tsv').read_text().splitlines(),delimiter='\t'))
    evidence={'compiler_pin':os.environ['K_PIN'],'exact3_pin':os.environ['EXACT3_PIN'],
              'groups':{},'checks':{},'mode':mode,'base':check_base()}
    errors=[]
    paths=[]
    unique=set()
    found=set()
    # Execute each group's own script from its own directory. This also
    # leaves its coverage and repro commands under the original owner.
    for g in groups:
        name=g['group']
        folder=Path(name)
        assert name not in found and (g['needs']=='-' or set(g['needs'].split(','))<=found)
        found.add(name)
        if not folder.is_dir(): continue
        script=folder/'check.sh'
        if name!='frames' and mode==['full']:
            if script.exists():
                print('Checking',name,flush=True)
                status=subprocess.run(['bash','./check.sh'],cwd=folder).returncode
                evidence['checks'][name]=status
                if status: errors.append(f'{name}/check.sh returned {status}')
            else:
                errors.append(f'{name}/check.sh missing')
        inputs=SOURCES if name=='frames' else candidates(folder)
        taken=[]
        for path in map(Path,inputs):
            raw=path.read_bytes()
            digest=hashlib.sha256(raw).hexdigest()
            if digest in unique: continue
            if re.search(rb'^owner ',raw,re.M):
                errors.append(f'{path} contains a standalone owner, use join.txt for the portable sources')
                continue
            if path.name=='shared.lsrk' and path!=Path('shared.lsrk') and 'vendor' not in path.parts:
                errors.append(f'{path} is a fork of the shared declarations')
                continue
            paths.append(path)
            taken.append(str(path))
            unique.add(digest)
        evidence['groups'][name]=taken
    dest=OUT/'combined'
    dest.mkdir(exist_ok=True)
    target=dest/'joined.lsrk'
    code=layout()+join(paths)
    target.write_text(code)
    evidence['sha256']=hashlib.sha256(code.encode()).hexdigest()
    try:
        evidence['shared']=probe()
        evidence['native']=build(target,'--static-lib',dest/'libjoined.a','--emit-abi',dest)
        evidence['wasm32']=wasm(target)
    except Exception as exc:
        errors.append(str(exc))
        raise
    finally:
        evidence.update(commands=COMMANDS,failures=errors,coverage=coverage(groups))
        if 'LC_LEAD_STATUS' in os.environ:
            evidence['lead_suite_exit']=int(os.environ['LC_LEAD_STATUS'])
        if mode==['full']:
            Path('combined.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print('Joined',list(evidence['groups']),len(paths),'sources;',len(evidence['shared']['records']),'imports',flush=True)
    if errors: raise SystemExit('\n'.join(errors))

if __name__=='__main__':
    main()
