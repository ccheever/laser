"""Check staged native imports and assemble the production graph exactly once."""
import csv
import hashlib
import json
import os
import re
import shutil
import subprocess
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

schema = Path('shared.lsrk')
freeze = '2418181e227169eeb6c65b91754d896c1c0091a614f39d72a6ab599c8c29a25c'

# First published group/path columns. Staffing changes leave them intact.
assignments = 'd84f2a9e7df909232e454522de3334e764fcdbace8de2f6ed3a70b2bda896409'

def coverage_rows():
    """Count each Rust file once. A delivered group owns its claims."""
    def read(path):
        with path.open() as f:
            rows = list(csv.DictReader(f))
        index = {r['rust_path']:r for r in rows}
        assert len(index)==len(rows), path
        return index

    root = read(Path('coverage.csv'))
    union = {}
    unassigned = set(root)
    with open('GROUPS.tsv') as f:
        for group in csv.DictReader(f, delimiter='\t'):
            folder = Path(group['group'])
            paths = group['paths'].split(',')
            if folder.name == 'names':
                rows = root
                unassigned.difference_update(paths)
            else:
                rows = read(folder/'coverage.csv')
            assert set(rows) == set(paths), folder
            for key,row in rows.items():
                assert key not in union, key
                assert row['k_paths'].split(), key
                for item in row['k_paths'].split():
                    # Some providers name the shared inputs relative to the grid root.
                    files = (Path(item), folder/item)
                    assert any(p.is_file() and p.resolve().is_relative_to(Path.cwd())
                               for p in files), (folder,item)
                union[key]=row
    assert not unassigned, unassigned
    return list(union.values())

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
    coverage = coverage_rows()
    assert sorted(files)==sorted(row['rust_path'] for row in coverage)
    if rust:
        for row in coverage:
            source = rust/row['rust_path']
            assert int(row['rust_lines']) == source.read_bytes().count(b'\n'), source
    # oracle and vendor are shared build inputs, not solver groups.
    extra = sorted(d.name for d in Path('.').iterdir()
                   if d.is_dir() and d.name not in ('oracle','vendor','shared') and d.name not in groups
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
    echoes = code.copy()
    code.append('from "echo.lsrk" import ' + ', '.join('echo_'+n for n,_ in records))
    count = 0
    for name, block in records:
        echoes.extend([f'pub fn echo_{name}(v: {name}) -> {name}:','\treturn v'])
        fields = re.findall(r'^\t(\w+): (u8|u32|u64|i32|i64)$', block, re.M)
        assert len(fields) == len(block.splitlines()), name
        count += len(fields)
        args = [(f, -i if t.startswith('i') else i) for i,(f,t) in enumerate(fields,1)]
        code.append('pub fn test_gd_import_'+name+'() -> bool:')
        code.append('\tlet x=echo_'+name+'('+name+'('+', '.join(f'{k}: {v}' for k,v in args)+'))')
        code.extend(f'\tif x.{k}!={v}: return false' for k,v in args)
        code.append('\treturn true')
    (work/'echo.lsrk').write_text('\n'.join(echoes)+'\n')
    code.extend(['@export_abi','pub fn gd_grid_imports() -> u32:'])
    code.extend('\tif not test_gd_import_'+n+'(): return 0' for n,_ in records)
    code.append('\treturn '+str(len(records)))
    src = work/'records.lsrk'
    src.write_text('\n'.join(code)+'\n')
    proof = json.loads(run(laser,'test',src,'--json'))
    assert proof['ok'] and proof['passed'] == len(records)
    module=work/'records.wasm'
    run(laser,'build',src,'--target=wasm32','--lean','--release','-o',module)
    imported=int(run('node','oracle/imports.js',module))
    assert imported==len(records)
    print('Imported',len(records),'records and read',count,'fields',flush=True)
    return dict(records=len(records),fields=count,arms=proof['arms'],wasm=imported,sha256=freeze)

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
        if group.name in ('geometry','place','tracks','sizing','lanes','support','lane_updates','patch','position','simple','frame'):
            expected={p for p in group.glob('*.lsrk') if p.name!='owner.lsrk'}
            assert expected=={p for p in files if p.parent==group},group
    assert len(set(files))==len(files), 'duplicate path in a SOURCES file'
    return files

def audit_join(text):
    # Keep the early declaration check that caught missing calls on the original pin.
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

def local_helpers(src):
    return src.replace('@export_abi\n','').replace('pub fn ','fn ')

def module_source(group):
    """Export one module's entries. Keep shared helpers local to its archive."""
    imports={'tracks': [], 'lanes': ['geometry','place'], 'support': ['geometry']}
    deps=[Path(name) for name in imports[group.name]]
    prefix=production(deps,schema.read_text(),distribution=False)
    code=local_helpers(prefix)+'\n'+'\n'.join(p.read_text() for p in sources([group]))
    audit_join(code)
    return code

def update_source():
    code=production([Path('geometry')],schema.read_text(),distribution=False)
    code+='\n'+Path('lanes/packing.lsrk').read_text()+'\n'+Path('lanes/rules.lsrk').read_text()
    return code.replace('@export_abi\n','')+'\n'+'\n'.join(p.read_text() for p in sources([Path('lane_updates')]))

def patch_source():
    code='\n'.join(Path(p).read_text() for p in (
        'vendor/layout/api/shared.lsrk','vendor/layout/unit/types.lsrk','vendor/layout/unit/lib.lsrk',
        'shared.lsrk','support/columns.lsrk','lane_updates/policy.lsrk'))
    return code.replace('@export_abi\n','')+'\n'+'\n'.join(p.read_text() for p in sources([Path('patch')]))

def position_source():
    code=production([Path('geometry')],schema.read_text(),distribution=False)
    return code.replace('@export_abi\n','')+'\n'+'\n'.join(p.read_text() for p in sources([Path('position')]))

def joined_source(groups, names):
    from seams import shared_source
    text=production(groups,names)+'\n'+shared_source()
    audit_join(text)
    return text

def joined(run, laser, work, groups, names):
    src=work/"joined.lsrk"
    src.write_text(joined_source(groups,names))
    proof=json.loads(run(laser,"build",src,"--lean","--release","--static-lib",work/"libjoined.a","--json"))
    assert proof["verification_mode"]=="lean4"
    assert proof["ok"] and (work/"libjoined.a").stat().st_size > 0
    stats=dict(sources=list(map(str,sources(groups))),approved=proof["lean_approved"],
               residual=proof["lean_total"]-proof["lean_approved"],sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    print('Grid join',stats,flush=True)
    return stats

def target_source(landed, names):
    """Join every production declaration, including the native session owners."""
    from seams import body
    if hashlib.sha256(schema.read_bytes()).hexdigest() != freeze:
        raise ValueError('frozen grid declarations changed')
    text = joined_source(landed, names)
    # Owner files sit outside SOURCES. Losing one must break the build
    # even when all of its callers are on the other side of the ABI.
    owners = [Path('names/owner.lsrk')]
    owners.extend(g/'owner.lsrk' for g in landed if (g/'owner.lsrk').is_file())
    owners.append(Path('shared/baseline_owner.lsrk'))
    text += '\n' + '\n'.join(body(path) for path in owners)
    # Check the assembled text independently of the concatenation order.
    files = [p for group in [Path('names'), *landed] for p in group.glob('*.lsrk')]
    files += [p for p in Path('shared').glob('*.lsrk')
              if not p.stem.endswith(('_test', '_refusal', 'refusals'))]
    for path in files:
        if text.count(body(path)) != 1:
            raise ValueError(f'missing or duplicate production source: {path}')
    # Wasm can use arenas within a call. Only the native session interface
    # can keep one between calls. Keep both bodies visible to Lean.
    for name in ('gd_baseline_store', 'gd_baseline_find'):
        signature = 'pub fn '+name+'('
        if text.count(signature) != 1:
            raise ValueError('unexpected baseline interface: '+name)
        text = text.replace(signature, 'fn '+name+'(')
    audit_join(text)
    declared = re.findall(r'^owner (\w+):', text, re.M)
    required = {'GdNames', 'GdTrackSession', 'GdPlacementCells', 'GdSizing',
                'GdWaterfall', 'GdHolds', 'GdBaselineMap'}
    if not required.issubset(declared) or len(set(declared)) != len(owners) or len(declared) != len(owners):
        raise ValueError(f'grid owner declarations disagree with sources: {declared}')
    if re.search(r'^\s*(?:pub )?fn test_', text, re.M):
        raise ValueError('test declaration in production grid join')
    return text, declared


def build_targets(run, laser, work, landed, names):
    text, owners = target_source(landed, names)
    source = work/'grid.lsrk'
    source.write_text(text)
    results = dict(sha256=hashlib.sha256(source.read_bytes()).hexdigest(), owners=owners)
    for target, path, args, magic in [
        ('native', work/'libgrid.a', ['--static-lib'], b'!<arch>\n'),
        ('wasm32', work/'grid.wasm', ['--target=wasm32','-o'], b'\0asm\x01\0\0\0'),
    ]:
        proof = json.loads(run(laser,'build',source,'--release','--lean','--json',*args,path))
        if not proof['ok'] or proof['verification_mode'] != 'lean4':
            raise ValueError(f'{target}: joined grid build failed Lean verification')
        artifact = path.read_bytes()
        if len(artifact) <= len(magic) or not artifact.startswith(magic):
            raise ValueError(f'{target}: invalid grid artifact')
        if target == 'wasm32' and (proof['target'] != target or proof['wasm_bytes'] != len(artifact)):
            raise ValueError('wasm32: module differs from build report')
        approved, total = proof['lean_approved'], proof['lean_total']
        if not (0 <= approved <= total and total > 0):
            raise ValueError(f'{target}: invalid Lean site counts')
        results[target] = dict(approved=approved, residual=total-approved, bytes=len(artifact))
        print(f'Joined grid {target}: {approved}/{total} Lean sites approved, {len(artifact)} bytes',flush=True)
    return results


def validate_staged_tests(folder):
    # All provider invocations currently name one entry. Keep each runner's
    # exit-status and result checks, and check version 2's entry list too.
    helper=Path('oracle/test_entries.py').read_text()
    pattern=r"""\b((?:c\.)?run)\(((?:c\.)?laser), *['"]test['"], *(\w+), *['"]--json['"](, *reject=\w+)?\)"""
    for file in (folder/'oracle').rglob('*.py'):
        source=file.read_text()
        edited,n=re.subn(pattern,r'grid_json_test(\1,\2,\3\4)',source)
        if n:
            before,sep,after=edited.partition('\ndef ')
            assert sep,file
            edited=before+'\n'+helper+'\n'+sep+after
            compile(edited,str(file),'exec')
            file.write_text(edited)


def sizing_fixture(folder):
    """Adapt only the disposable runner to the already integrated frame."""
    script=folder/'oracle/check.py'
    runner=script.read_text()
    runner=runner.replace('output=run(laser,"test",src,reject=True)',
                          'output=run(laser,"test",src,"--native-timeout-ms","3600000",reject=True)')
    script.write_text(runner)
    # The placement overlay now also performs the two frame replacements
    # formerly done by sizing. Check its output before running the controls.
    script=folder/'oracle/integration.py'
    runner=script.read_text()
    if 'coverage_loan(grid / "src")' in (folder.parent/'place/oracle/integration.py').read_text():
        start=runner.index('    replace(grid/"src/lib.rs",SEAM_FLAGS,')
        end=runner.index('    for name in ("lib","placement","sizing"):',start)
        runner=runner[:start]+'''    frame=(grid/"src/lib.rs").read_text()
    assert "placement.repeat_flags |= 4 << axis;" in frame
    assert "let coverage = self.placement.as_ref().unwrap();" in frame
'''+runner[end:]
        compile(runner,str(script),'exec')
        script.write_text(runner)


def group_directory(group, work):
    # Stage each writer's sources and imports without changing its checkout.
    if group.name not in ('tracks','sizing'):
        return group
    stage=work/('stage_'+group.name)
    stage.mkdir()
    shutil.copytree(group,stage/group.name)
    shutil.copyfile(schema,stage/schema)
    shutil.copytree('vendor/layout',stage/'vendor/layout')
    (stage/group.name/'evidence.json').unlink(missing_ok=True)
    if group.name=='sizing':
        for sibling in ('shared','place'):
            shutil.copytree(sibling,stage/sibling)
        (stage/'oracle').mkdir()
        for src in Path('oracle').glob('*.py'):
            shutil.copyfile(src,stage/src)
        sizing_fixture(stage/group.name)
        (stage/'tracks').mkdir()
        for src in track_inputs():
            shutil.copyfile(src,stage/src)
    else:
        from arena_stage import enable
        enable(stage/group.name)
    return stage/group.name

def track_inputs():
    return [Path('tracks/math.lsrk'),Path('tracks/stages.lsrk')]

def placement_capture(data):
    # The stock suite embeds its scratch path in the v2 per-test report.
    # Keep every test and use the same path as its recorded command.
    stock=data['fixtures']['stock']
    if 'entries' in stock:
        from test_entries import validate_grid_report
        entry,=stock['entries']
        assert Path(entry['path']).name=='stock.lsrk'
        validate_grid_report(json.dumps(stock),[entry['path']],False)
        entry['path']='$WORK/stock.lsrk'
    return data


def summary(group, artifact, staged):
    data=json.loads(artifact.read_text())
    if group.name=='place':
        placement_capture(data)
    fields=('rust','compiler','rustc','rung1','rung2','rung3','wasm','harvest',
            'abi_guards','owner_traces','additional_ignored_block','owner_cycles',
            'edge_probes','release_sweep','owner_cases','owner_allocation_refusal','targets','full','fixtures','adapter','retirement','supplemental','adapter_rows','audit_edges','skipped_calls_refused','trace_coverage','transactions_sha256')
    info={k:data[k] for k in fields if k in data}
    info['command']='cd '+str(group)+' && bash ./check.sh'
    info['staged']=staged
    return info

def checks(groups,work,details,cache):
    import fixed
    # The production archive already built in dependency order. Independent
    # replays write to disjoint directories. Collect them in manifest order.
    # Some group runners write vectors and evidence alongside their inputs.
    # Give them a disposable grid tree, including the sibling imports.
    replay=work/'replays'
    replay.mkdir()
    shutil.copyfile(schema,replay/schema)
    for folder in [Path('oracle'),Path('vendor'),Path('shared'),Path('names'),*groups]:
        shutil.copytree(folder,replay/folder)
    for filename in ('GROUPS.tsv','coverage.csv'):
        shutil.copyfile(filename,replay/filename)

    def run_group(group):
        script=group/'check.sh'
        if not script.exists():
            print('Awaiting',script,flush=True)
            return None, None
        print('Running',script,flush=True)
        directory=group_directory(group,work)
        adapted=directory!=group
        if not adapted:
            directory=replay/group
            # A successful process must produce its own fresh result.
            if group.name not in ('geometry','place'):
                (directory/'evidence.json').unlink(missing_ok=True)
        fixed.stage(directory, group.name, cache.hits.get(group.name), fast=group.name in cache.fast)
        validate_staged_tests(directory)
        env=os.environ.copy()
        if adapted or group.name in ('geometry','place'):
            target=work/('cargo-'+group.name)
            env['CARGO_TARGET_DIR']=str(target)
            if env.get('GRID_COMPILER_COMMIT'):
                env['LASER_COMMIT']=env['GRID_COMPILER_COMMIT']
        status=subprocess.run(['bash','./check.sh'],cwd=directory,env=env).returncode
        if status or details is None:
            return status, None
        artifact=directory/'evidence.json'
        if group.name=='geometry':
            artifact=target/'geometry-results/evidence.json'
        elif group.name=='place':
            (artifact,)=target.glob('grid-place-*/evidence.json')
        elif adapted:
            # Tracks writes beside its sources. Sizing writes under its target.
            outputs=list(target.glob('*/evidence.json'))
            if artifact.exists(): outputs.append(artifact)
            (artifact,)=outputs
        if group.name == 'place' and group.name in cache.hits:
            assert (directory/'oracle/vectors.txt').read_bytes() == (group/'oracle/vectors.txt').read_bytes()
        report=summary(group,artifact,adapted)
        cache.check_replay(group.name, report)
        return status,report

    workers=int(os.environ.get('GRID_CHECK_JOBS','1'))
    assert workers in (1,2)
    results={}
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for group,(status,report) in zip(groups,pool.map(run_group,groups)):
            if status is not None: results[str(group)]=status
            if report is not None: details[str(group)]=report
    return results

def provider_sources():
    """Return the same three units for the build and evidence audit."""
    track=module_source(Path('tracks'))
    owner=local_helpers(track)+'\n'+Path('tracks/owner.lsrk').read_text()
    sizing=[Path('vendor/layout/unit/'+name+'.lsrk') for name in ('types','lib')]
    sizing+=[schema,*track_inputs(),*sources([Path('sizing')]),Path('sizing/owner.lsrk')]
    return {
        'tracks': (track, None),
        'session': (owner, 'GdTrackSession'),
        'sizing': (local_helpers('\n'.join(p.read_text() for p in sizing)), 'GdSizing'),
    }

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

    return {name:library(name, text, owner)
            for name, (text, owner) in provider_sources().items()}
