"""Check staged native imports and assemble the production graph exactly once."""
import csv
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from collections import Counter
from pathlib import Path

schema = Path('shared.lsrk')
freeze = '2418181e227169eeb6c65b91754d896c1c0091a614f39d72a6ab599c8c29a25c'

# First published group/path columns. Staffing changes leave them intact.
assignments = 'd84f2a9e7df909232e454522de3334e764fcdbace8de2f6ed3a70b2bda896409'

def inventory(rust=None):
    groups = []
    files = []
    published = 'group\tpaths\n'
    with open('GROUPS.tsv') as f:
        for row in csv.DictReader(f, delimiter='\t'):
            name = row['group']
            published += name + '\t' + row['paths'] + '\n'
            assert re.fullmatch(r'[a-z0-9_]+', name) and name not in groups
            assert set(row['needs'].split(',')) <= set(groups) | {'-'}, name
            assert row['ready'] in ('yes','no') and row['state'] in ('done','lead','open','staffed')
            groups.append(name)
            files.extend(row['paths'].split(','))
    assert hashlib.sha256(published.encode()).hexdigest() == assignments, 'published grid assignment changed'
    assert len(files) == len(set(files)) == 22
    with open('coverage.csv') as f:
        coverage = list(csv.DictReader(f))
    assert sorted(files)==sorted(row['rust_path'] for row in coverage)
    for row in coverage:
        for path in row['k_paths'].split():
            assert Path(path).is_file(), path
        if rust:
            source = rust/row['rust_path']
            assert int(row['rust_lines'])==source.read_bytes().count(b'\n'), source
    # oracle and vendor are shared build inputs, not solver groups.
    extra = sorted(d.name for d in Path('.').iterdir()
                   if d.is_dir() and d.name not in ('oracle','vendor') and d.name not in groups
                   and ((d/'check.sh').exists() or (d/'SOURCES').exists() or any(d.glob('*.lsrk'))))
    assert not extra, 'missing GROUPS.tsv rows: '+', '.join(extra)
    if rust:
        assert sorted(files) == sorted(str(p.relative_to(rust)) for p in (rust/'layout/grid').rglob('*.rs'))
    return [Path(g) for g in groups if g != 'names' and Path(g).is_dir()]

def imports(run, laser, work):
    assert hashlib.sha256(schema.read_bytes()).hexdigest() == freeze
    shutil.copy(schema, work)
    records = re.findall(r'^pub record (\w+):\n((?:\t.*\n)+)', schema.read_text(), re.M)
    assert len(records) == 30
    code = ['from "shared.lsrk" import ' + ', '.join(n for n,_ in records)]
    count = 0
    for name, block in records:
        fields = re.findall(r'^\t(\w+): (u8|u32|u64|i32|i64)$', block, re.M)
        assert len(fields) == len(block.splitlines()), name
        count += len(fields)
        args = [(f, -i if t.startswith('i') else i) for i,(f,t) in enumerate(fields,1)]
        code.append('pub fn test_gd_import_'+name+'() -> bool:')
        code.append('\tlet x='+name+'('+', '.join(f'{k}: {v}' for k,v in args)+')')
        code.extend(f'\tif x.{k}!={v}: return false' for k,v in args)
        code.append('\treturn true')
    src = work/'records.lsrk'
    src.write_text('\n'.join(code)+'\n')
    proof = json.loads(run(laser,'test',src,'--json'))
    assert proof['ok'] and proof['passed'] == len(records)
    print('Imported',len(records),'records and read',count,'fields',flush=True)
    return dict(records=len(records),fields=count,arms=proof['arms'],sha256=freeze)

def sources(groups):
    files = []
    for group in groups:
        manifest = group/'SOURCES'
        if manifest.exists():
            for line in manifest.read_text().splitlines():
                path = line.strip()
                if path and not path.startswith('#'):
                    file = group/path
                    assert file.resolve().is_relative_to(group.resolve()) and file.suffix == '.lsrk'
                    files.append(file)
        else:
            files.extend(sorted(f for f in group.glob('*.lsrk') if f.name!='owner.lsrk'))
        if group.name in ('geometry','place','tracks','sizing','support'):
            expected={p for p in group.glob('*.lsrk') if p.name!='owner.lsrk'}
            assert expected=={p for p in files if p.parent==group},group
    assert len(set(files))==len(files), 'duplicate path in a SOURCES file'
    return files

def audit_join(text):
    # The pinned compiler can silently return zero for missing calls.
    # Strip comments and byte strings before collecting grid and dependency calls.
    code=re.sub(r'//[^\n]*|b?"(?:\\.|[^"\\])*"', '', text)
    declarations=Counter(re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)",code))
    duplicates=sorted(name for name,n in declarations.items() if n>1)
    assert not duplicates, 'duplicate declarations in grid join: '+', '.join(duplicates)
    calls=set(re.findall(r'\b((?:gd|la|lu|base)_\w+)\s*\(',code))
    functions=set(re.findall(r'\bfn\s+(\w+)\s*\(',code))
    missing=sorted(calls-functions)
    assert not missing, 'unresolved calls in grid join: '+', '.join(missing)

def production(groups, names, distribution=True):
    files = [Path("vendor/layout/api/shared.lsrk")]
    files += [Path("vendor/layout/unit", name+".lsrk") for name in ("types","lib")]
    if distribution:
        files.append(Path("vendor/layout/unit/distribution.lsrk"))
    files += [Path("vendor/layout/api/core", name+".lsrk") for name in ("types","ratio","host","budget")]
    files.extend(Path("vendor/layout/api/lengths",n+".lsrk") for n in
                 ("core_power","percentage","calculation","resolve","style_forms"))
    files.append(Path("vendor/layout/api/views/scroll.lsrk"))
    text = "\n".join(f.read_text() for f in files)+"\n"+names
    for file in sources(groups):
        text += '\n'+re.sub(r'(?m)^from "[^"]+" import [^\n]+$', '', file.read_text())
    audit_join(text)
    return text

def joined(run, laser, work, groups, names):
    src=work/"joined.lsrk"
    src.write_text(production(groups,names))
    proof=json.loads(run(laser,"build",src,"--lean","--release","--static-lib",work/"libjoined.a","--json"))
    assert proof["verification_mode"]=="lean4"
    assert proof["ok"] and (work/"libjoined.a").stat().st_size > 0
    stats=dict(sources=list(map(str,sources(groups))),approved=proof["lean_approved"],
               residual=proof["lean_total"]-proof["lean_approved"],sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    print('Grid join',stats,flush=True)
    return stats

def track_vectors(path):
    # f785e2012 landed additional Rust inputs before its vector refresh.
    # Keep every original answer in order and compare the augmented stream
    # byte for byte against a fresh harvest in the ordinary group check.
    if hashlib.sha256(path.read_bytes()).hexdigest() != 'cd0db79f7574977225bd8da7253fef6de597a1bb1eb4889c1da2a7c6d5bc37d6':
        return
    rows=path.read_text().splitlines()
    for line in Path('oracle/extra-tracks.tsv').read_text().splitlines():
        index, row=line.split('\t')
        rows.insert(int(index), row)
    raw=('\n'.join(rows)+'\n').encode()
    assert hashlib.sha256(raw).hexdigest() == '51560488eae3bc2c540b86d032a5f57a52de29c32e43178c917ac35db0fdf982'
    path.write_bytes(raw)

def group_directory(group, work):
    # Stage each writer's sources and imports without changing its checkout.
    if group.name not in ('tracks','sizing'):
        return group
    stage=work/('stage_'+group.name)
    stage.mkdir()
    shutil.copytree(group,stage/group.name)
    shutil.copyfile(schema,stage/schema)
    shutil.copytree('vendor/layout',stage/'vendor/layout')
    script=(group/'oracle/check.py').read_text()
    if 'lengths/percentage.lsrk' in script and 'lengths/core_power.lsrk' not in script:
        # Both group builds need the API's power helper beside percentage.
        lengths=stage/'vendor/layout/api/lengths'
        percent=lengths/'percentage.lsrk'
        percent.write_bytes((lengths/'core_power.lsrk').read_bytes()+b'\n'+percent.read_bytes())
        print('Staging core_power before percentage for', group, flush=True)
    if group.name=='sizing':
        (stage/'tracks').mkdir()
        for src in track_inputs():
            shutil.copyfile(src,stage/src)
    if group.name=='tracks':
        track_vectors(stage/'tracks/oracle/vectors.tsv')
    if group.name=='tracks' and sys.platform=='darwin' and '-Clto=' not in script:
        # The shipping release rlibs contain thin bitcode on macOS.
        flags='"-Cpanic=abort","-Adead_code"'
        assert script.count(flags)==1
        print('Linking the tracks harvest with -Clto=thin',flush=True)
        (stage/group.name/'oracle/check.py').write_text(script.replace(flags,flags+',"-Clto=thin"'))
    return stage/group.name

def track_inputs():
    return [Path('tracks/math.lsrk'),Path('tracks/stages.lsrk')]

def summary(group, artifact, staged):
    data=json.loads(artifact.read_text())
    fields=('rust','compiler','rustc','rung1','rung2','rung3','wasm','harvest',
            'abi_guards','owner_traces','additional_ignored_block','owner_cycles',
            'targets','supplemental','adapter_rows')
    info={k:data[k] for k in fields if k in data}
    info['command']='cd '+str(group)+' && bash ./check.sh'
    info['staged']=staged
    return info

def checks(groups,work,details=None):
    results = {}
    for group in groups:
        script = group/'check.sh'
        if script.exists():
            print('Running',script,flush=True)
            directory=group_directory(group,work)
            env=os.environ.copy()
            if directory!=group:
                # Both group scripts publish in a fresh child of the target.
                # Isolate Cargo fingerprints and read only this run's evidence.
                target=work/('cargo-'+group.name)
                env['CARGO_TARGET_DIR']=str(target)
                if env.get('GRID_COMPILER_COMMIT'):
                    env['LASER_COMMIT']=env['GRID_COMPILER_COMMIT']
            results[str(group)] = subprocess.run(['bash','./check.sh'],cwd=directory,env=env).returncode
            if not results[str(group)] and details is not None:
                artifact=directory/'evidence.json'
                if directory!=group:
                    (artifact,)=target.glob('*/evidence.json')
                details[str(group)]=summary(group,artifact,directory!=group)
        else:
            print('Awaiting',script,flush=True)
    return results

def provider_libraries(run, laser, work, abi):
    """Build the adapter-facing libraries without editing staffed directories."""
    def library(name, text, owner=None):
        audit_join(text)
        src=work/(name+'.lsrk')
        src.write_text(text)
        args=['--owner',owner] if owner else []
        proof=json.loads(run(laser,'build',src,*args,'--release','--lean','--emit-abi',abi,
                             '--static-lib',abi/('lib'+name+'.a'),'--json'))
        assert proof['verification_mode']=='lean4'
        assert (proof['owner']==owner if owner else proof['ok'])
        assert (abi/(name+'.rs')).exists()
        if owner:
            sites=proof['lean_ir']
            approved,total=sites['approved'],sites['total']
        else:
            approved,total=proof['lean_approved'],proof['lean_total']
        return dict(approved=approved,residual=total-approved,
                    sha256=hashlib.sha256(src.read_bytes()).hexdigest())

    track=production([Path('tracks')],schema.read_text(),distribution=False)
    owner=track.replace('@export_abi\n','').replace('pub fn ','fn ')+'\n'+Path('tracks/owner.lsrk').read_text()
    sizing=[Path('vendor/layout/unit/'+name+'.lsrk') for name in ('types','lib')]
    sizing+=[schema,*track_inputs(),*sources([Path('sizing')]),Path('sizing/owner.lsrk')]
    return dict(tracks=library('tracks',track),
                session=library('session',owner,'GdTrackSession'),
                sizing=library('sizing','\n'.join(p.read_text() for p in sizing),'GdSizing'))
