"""Run independently landed checks, then certify one ordered corpus library."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from check import COMMANDS, OUT, SOURCES, build, build_owner, join, layout, native, native_imports, wasm
from records import probe
from vendor import check_base
from scope import coverage


def production_files(folder):
    for path in sorted(folder.rglob('*.lsrk')):
        parts=path.relative_to(folder).parts
        if {'vendor','oracle','tests','fixtures','repro','target'} & set(parts): continue
        if path.stem=='tests' or path.stem.endswith('_test'): continue
        yield path


def candidates(folder):
    # A partial join.txt must never hide a new portable implementation.
    manifest=folder/'join.txt'
    if folder.name=='frames':
        inputs=list(map(Path,SOURCES))
        origin='SOURCES in oracle/check.py'
    elif manifest.is_file():
        inputs=[]
        origin=str(manifest)
        for line in manifest.read_text().splitlines():
            relative=line.split('#',1)[0].strip()
            if not relative: continue
            path=folder/relative
            if not path.resolve().is_relative_to(folder.resolve()) or not path.is_file():
                raise ValueError(f'invalid entry in {manifest}: {relative}')
            inputs.append(path)
    else:
        return list(production_files(folder))
    listed={p.resolve() for p in inputs}
    missing=[str(p) for p in production_files(folder) if p.resolve() not in listed
             and not re.search(rb'^owner ',p.read_bytes(),re.M)]
    if missing:
        raise ValueError(f'{origin} omits portable K: {", ".join(missing)}')
    return inputs


def compile_only(code, evidence):
    # Keep the build artifacts at the paths used by the original build command.
    # Only the measurement owner must be compiled outside the portable unit.
    target=OUT/'corpus.lsrk'
    target.write_text(code)
    evidence['native']=native(target)
    evidence['wasm32']=wasm(target)
    evidence['owner']=build_owner(layout()+join(['frames/measurements.lsrk']))
    evidence['imports']=native_imports()
    evidence['commands']=COMMANDS
    (OUT/'build.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print('Joined',len(evidence['groups']),'groups,',evidence['joined_sources'],'portable sources',
          'native',evidence['native'],'wasm32',evidence['wasm32'],'owner',evidence['owner'],flush=True)


def main():
    if sys.argv[1:2]==['adapter']:
        # Keep standalone group probes on their own dependency sets. The
        # combined Rust adapter links every canonical sibling exactly once.
        import check
        sys.argv.pop(1)
        for module in sorted(Path('shared').glob('*.lsrk')):
            if str(module) not in SOURCES:
                SOURCES.append(str(module))
        return check.main()
    mode=sys.argv[1:] or ['full']
    if mode==['build']:
        (OUT/'build.json').unlink(missing_ok=True)
    groups=list(csv.DictReader(Path('GROUPS.tsv').read_text().splitlines(),delimiter='\t'))
    evidence={'compiler_pin':os.environ['K_PIN'],'exact3_pin':os.environ['EXACT3_PIN'],
              'groups':{},'checks':{},'mode':mode,'base':check_base()}
    if mode!=['build']:
        subprocess.run(['bash','shared/check.sh'],check=True)
        evidence['seams']=json.loads(Path('shared/evidence.json').read_text())
        for key in ('compiler_pin','exact3_pin'):
            assert evidence['seams'][key]==evidence[key]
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
                    report=json.loads((folder/'evidence.json').read_text())
                    for pin in ('compiler_pin','exact3_pin'):
                        if report.get(pin)!=evidence[pin]:
                            errors.append(f'{name} produced evidence for a different {pin}')
            else:
                errors.append(f'{name}/check.sh missing')
        try:
            inputs=candidates(folder)
        except ValueError as exc:
            if mode==['build']:
                raise SystemExit(str(exc)) from None
            errors.append(str(exc))
            continue
        taken=[]
        for path in inputs:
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
    # Shared modules which do not yet have an integrated consumer still
    # participate in the joined build and the sibling-module tests.
    for path in sorted(Path('shared').glob('*.lsrk')):
        digest=hashlib.sha256(path.read_bytes()).hexdigest()
        if digest not in unique:
            paths.append(path)
            unique.add(digest)
    evidence['shared_modules']=[str(p) for p in paths if p.parent==Path('shared')]
    evidence['joined_sources']=len(paths)
    code=layout()+join(paths)
    evidence['sha256']=hashlib.sha256(code.encode()).hexdigest()
    if mode==['build']:
        if errors: raise SystemExit('\n'.join(errors))
        return compile_only(code,evidence)
    dest=OUT/'combined'
    dest.mkdir(exist_ok=True)
    target=dest/'joined.lsrk'
    target.write_text(code)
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
            if evidence['lead_suite_exit'] in (0,3):
                root=json.loads(Path('evidence.json').read_text())
                if root['compiler_sha256']!=hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest():
                    errors.append('compiler executable changed during root check')
                for pin in ('compiler_pin','exact3_pin'):
                    if root.get(pin)!=evidence[pin]:
                        errors.append(f'root produced evidence for a different {pin}')
        if mode==['full']:
            Path('combined.json').write_text(json.dumps(evidence,indent=2)+'\n')
        else:
            Path('shared/joined.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print('Joined',list(evidence['groups']),len(paths),'sources;',len(evidence['shared']['records']),'imports',flush=True)
    if errors: raise SystemExit('\n'.join(errors))

if __name__=='__main__':
    main()
