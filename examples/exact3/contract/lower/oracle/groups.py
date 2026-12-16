"""Discover group checks and join production files in the published order."""
from pathlib import Path
from contextlib import contextmanager
import csv,fcntl,hashlib,json,os,re,runpy,shlex,shutil
from parity_report import parity_report
from join import import_records,joined,parts,src,syntax_parts
from records import portable,probe
from shared import PLAN_ROWS, CHECKED_MODULES, builder_sources, route_sources, shared_checks

def entries(root, name):
    manifest=root/name
    if not manifest.exists():
        return []
    return [line for raw in manifest.read_text().splitlines()
            if (line:=raw.split('#',1)[0].strip())]

def groups():
    with (src/'GROUPS.tsv').open() as f:
        for record in csv.DictReader(f,delimiter='\t'):
            directory=src/record['group']
            if directory.is_dir():
                yield directory

# Use group-specific order until the group supplies a sources.txt.
orders = {
    'locales': ['intersect','projection','live_time'],
    'assets': ['font_axes','bundled','sounds','images','color_profile','confined'],
    'sources': ['root_names','fetches'],
}
base_deps = {'tags':['number'], 'locales':['number'], 'assets':['digest'], 'sources':['table']}
vendor_deps = {
    'tags':['contract/syntax/'+name for name in syntax_parts],
    'styles':['plan/types','plan/semantics/sources','num/records','num/decimal','num/lib','num/writer','num/utf8','num/digits','num/text','num/js','base/libm/remainder',
              'forma/types','forma/core/name','forma/core/lex','forma/core/conditions',
              'forma/core/grammar','forma/values/measure']+[
        'kernel/style/vendor/kernel/schema/'+name for name in ('types','rom','common','build/rows','numbers','vocabulary','node','metrics')],
    'term':['plan/types','plan/reader','plan/code/layout','plan/code/decode'],
    'params':['forma/shared/folding'],
    'assets':['plan/semantics/paths'],
    'sources':['contract/types/shared','contract/types/lead/url'],
}


def sources(folder):
    if folder.name=='foundation':
        return [folder/(part+'.lsrk') for part in parts]
    if (folder/'sources.txt').exists():
        return [folder/rel for rel in entries(folder,'sources.txt')]
    ranked = [folder/(f+'.lsrk') for f in orders.get(folder.name, [])]
    return ranked+[p for p in sorted(folder.glob('*.lsrk')) if p not in ranked if not p.stem.startswith(('test_', 'check_'))
            and not p.stem.endswith(('_tests','_test')) and p.stem!='tests']

def canonical_vendor(path, key, aliases):
    # Motion's new tree nests the same modules by group. The lower
    # vendor directory keeps the original single namespace.
    if key.parts[0]=='motion':
        key=Path('motion')/key.name
    target=src/'vendor'/key
    if target.is_file() and target.read_bytes()==path.read_bytes():
        return target,key
    # During the migration to exact-num and shared libm, keep both
    # snapshots pinned. Never silently substitute a new group copy.
    old=aliases.get(path.relative_to(src))
    if not old or hashlib.sha256(path.read_bytes()).hexdigest()!=old['group_sha256']:
        raise ValueError(f'unreviewed vendor difference: {path} versus {target}')
    if path.relative_to(src)==Path('graphics/vendor/color/decimal.lsrk') and old['joined_copy']=='-':
        # The old decimal parser is absent from the new color library.
        return None,key
    if target!=src/old['joined_copy'] or hashlib.sha256(target.read_bytes()).hexdigest()!=old['joined_sha256']:
        raise ValueError(f'changed vendor replacement: {target}')
    return target,key


def vocabulary_motion(source):
    """Reuse the group's selector and only share matching declarations."""
    from cli import declarations, normalized
    root=src/'vocabulary'
    provider=runpy.run_path(str(root/'oracle/motion.py'))['provider']
    supplied=declarations(source)[1]
    parts=declarations(provider(root,''))[1]
    # The kernel also has a start-only svg_trim. The numeric provider
    # uses a standalone UTF-8 reader instead of base_validate.
    qualify={}
    for name in parts.keys() & supplied.keys():
        if normalized(parts[name]).strip()==normalized(supplied[name]).strip():
            continue
        if name not in ('svg_trim','num_utf8'):
            raise ValueError(f'vocabulary motion dependency differs: {name}')
        qualify[name]='cl_dataset_'+name
    selected={key:body for key,body in parts.items() if key not in supplied or key in qualify}
    body='\n'.join(selected.values())
    for name,local in sorted(qualify.items()):
        if local in supplied or local in parts:
            raise ValueError(f'duplicate vocabulary motion helper: {local}')
        body=re.sub(r'\b'+name+r'\b',local,body)
    # List only files from which the selector contributes a declaration.
    motion=root/'vendor/motion'
    paths=[motion/rel for rel in entries(motion,'join')]
    paths.extend(root/'vendor/kernel/style'/rel for rel in (
        'vendor/svg-parse/types.lsrk','vendor/svg-parse/text.lsrk',
        'svg/length.lsrk','style_viewport.lsrk','effects/paint.lsrk'))
    paths.append(root/'motion.lsrk')
    used=[]
    remaining=set(selected)
    for path in paths:
        keys=set(re.findall(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',path.read_text(),re.M))
        if keys & remaining:
            remaining-=keys
            used.append(path)
    if remaining:
        raise ValueError(f'unlisted vocabulary motion definitions: {sorted(remaining)}')
    return used,body


def syntax_helpers(source):
    """Import the production normalizer and the guard, derive and action helpers."""
    from cli import declarations, normalized, reachable
    from shared import private
    root=src/'vendor/contract/syntax'
    paths=[root/(key+'.lsrk') for key in ('shared','tree/schema','tree/store','tree/vnext',
           'walk/walk','normalize/store','normalize/objects','normalize/document','inline/routes')]
    package='\n'.join(joined(p).expandtabs(2) for p in paths)
    code=reachable(package,['cs_norm_read','cs_guard_root_resources']).replace('@export_abi\n','')
    # The syntax owner's derive and action pass reuses the same tree
    # accessors. Share only identical declarations across both closures.
    action=root/'shared/action_kernel.lsrk'
    paths.append(action)
    live=declarations(source)[1]
    helpers=[]
    for part in (code,joined(action).expandtabs(2)):
        for name,body in declarations(part)[1].items():
            if name in live:
                if normalized(live[name])!=normalized(body):
                    raise ValueError(f'syntax dependency differs: {name}')
            else:
                live[name]=body
                helpers.append(body)
    return paths,private('\n'.join(helpers))


def owner_providers(source):
    """Share the Plan codec and keep Forma's own math and UTF-8 paths."""
    from cli import declarations, normalized, reachable
    from shared import private
    plan=src/'vendor/plan/shared'
    forma=src/'vendor/forma/shared'
    files=[plan/'plan.lsrk',forma/'forma_probe_kernel.lsrk',forma/'probe.lsrk']
    code='\n'.join(joined(path).expandtabs(2) for path in [plan/'records.lsrk',files[0]])
    codec=reachable(code,['plan_collection_save','plan_collection_save_paged','plan_collection_save_account'])
    kernel='\n'.join(joined(path).expandtabs(2) for path in files[1:])
    _,live=declarations(source)
    parts=[]
    def clean(body):
        return normalized(body).removeprefix('@export_abi\n').strip()
    for package,allowed in ((codec,set()),(kernel,{'motion_math_exp','motion_math_expm1',
                                                  'motion_spring_basis','num_utf8'})):
        _,decls=declarations(package)
        common=decls.keys() & live.keys()
        separate={name for name in common if clean(decls[name])!=clean(live[name])}
        if separate-allowed:
            raise ValueError(f'provider definitions differ: {sorted(separate-allowed)}')
        # A caller with the same spelling and text may still call a
        # different function. Keep that caller local to its provider.
        if separate:
            refs={k:set(re.findall(r'\b\w+\b',re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*','',decls[k])))
                  for k in common}
            while more:={k for k in common-separate if refs[k] & separate}:
                separate.update(more)
        names={k:'cl_forma_probe_'+k for k in separate}
        if set(names.values()) & (live.keys() | decls.keys()):
            raise ValueError('Forma helper name collides with joined code')
        def rename(match):
            return names.get(match[1],match[0])
        for name,body in decls.items():
            if name in common and name not in separate:
                continue
            body=private(body)
            if names:
                body=re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*|\b(\w+)\b',rename,body)
            live[names.get(name,name)]=body
            parts.append(body)
    return files,'\n'.join(parts)


def assemble():
    with (src/'oracle/vendor-aliases.tsv').open() as manifest:
        aliases={Path(row['group_copy']):row for row in csv.DictReader(manifest,delimiter='\t')}
    base=['fields.lsrk','text.lsrk','checksum.lsrk','radix.lsrk','cursor.lsrk']
    group_paths={}
    deps=[*PLAN_ROWS,*CHECKED_MODULES]
    for folder in groups():
        for module in vendor_deps.get(folder.name,[]):
            if module not in deps:
                deps.append(module)
        for module in base_deps.get(folder.name,[])+entries(folder,'base.txt'):
            module=Path(module).with_suffix('.lsrk').as_posix()
            if module not in base:
                base.append(module)
        files=sources(folder)
        # Visits imports typed, which imports the expression assembler.
        # Only the flat library can include both in the same source.
        if folder.name=='expressions' and folder/'visits.lsrk' not in files:
            files.append(folder/'visits.lsrk')
        for file in files:
            assert file.is_file() and file.resolve().is_relative_to(folder),file
        if files:
            group_paths[folder.name]=files
    # Resolve relative Plan entries in base.txt before matching the
    # manifest copies supplied by the group lanes.
    # A group's base.txt may name a kernel schema helper that styles
    # already supplies. Preserve the schema's ROM-before-common order.
    base=[name for name in base if not (name.startswith('../kernel/') and name[3:-5] in deps)]
    paths=[(src/'vendor/base'/name).resolve() for name in base]
    paths.extend(src/'vendor'/(name+'.lsrk') for name in deps)
    paths=list(dict.fromkeys(paths))
    shared={p.relative_to(src/'vendor'):p for p in paths}
    paths.append(src/'types.lsrk')
    paths.extend(sorted(p for p in (src/'shared').glob('*.lsrk') if not p.stem.endswith('_test')))
    for group,files in group_paths.items():
        for path in files:
            root=src/group/'vendor'
            if path.is_relative_to(root):
                key=path.relative_to(root)
                if key.parts[0] in ('motion','color') or key==Path('contract/syntax/tree/spelling.lsrk'):
                    path,key=canonical_vendor(path,key,aliases)
                    if path is None:
                        continue
                if key==Path('plan/sources.lsrk'):
                    key=Path('plan/semantics/sources.lsrk')
                if key==Path('plan/paths.lsrk'):
                    key=Path('plan/semantics/paths.lsrk')
                if key in shared:
                    existing=shared[key]
                    if joined(existing).rstrip('\n')!=joined(path).rstrip('\n'):
                        raise ValueError(f'{path} differs from shared {existing}')
                    continue
                shared[key]=path
            paths.append(path)
    assert len(set(map(Path.resolve,paths)))==len(paths)
    names={}
    bodies=[]
    for path in paths:
        body=joined(path).expandtabs(2)
        if path==src/'vendor/contract/syntax/shared/calls.lsrk':
            # Expansion imports only host command classification. The
            # standalone Ambiguous view and syntax's frozen record differ.
            from cli import reachable
            body=reachable(body,['cs_call_host'])
        if path==src/'vendor/forma/shared/materialize.lsrk':
            # These arena operations belong inside the params slice ABI.
            for fn in ('forma_materialize','forma_probe_fold'):
                body=body.replace('pub fn '+fn+'(', 'fn '+fn+'(')
        for symbol in re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',body,re.M):
            if symbol in names:
                raise ValueError(f'{path}: duplicate {symbol} from {names[symbol]}')
            names[symbol]=path
        bodies.append(body)
    route_files,typed=route_sources(src)
    for symbol in re.findall(r'^(?:pub )?(?:fn|const|record) (\w+)',typed,re.M):
        if symbol in names:
            raise ValueError(f'route projection duplicates {symbol} from {names[symbol]}')
    paths.extend(route_files)
    bodies.append(typed.replace('pub fn ct_routes_expand_path(', 'fn ct_routes_expand_path('))
    source='\n'.join(bodies)
    modules,suffix=builder_sources(src,source)
    source+='\n'+suffix
    paths.extend(modules)
    assets=src/'assets'
    additions=entries(assets,'builder.txt')
    if additions:
        project=runpy.run_path(str(assets/'oracle/plan.py'))['plan_sources']
        source+='\n'+project(assets,source,additions)
        for rel in additions:
            path=assets/rel
            paths.append(path)
            source+='\n'+joined(path).expandtabs(2)
        paths.extend(src/'vendor/plan/shared'/file for file in ('rows.lsrk','tables.lsrk'))
    motion,helpers=vocabulary_motion(source)
    source+='\n'+helpers
    paths.extend(p for p in motion if p not in paths)
    providers,helpers=owner_providers(source)
    source+='\n'+helpers
    paths.extend(providers)
    syntax,helpers=syntax_helpers(source)
    source+='\n'+helpers
    paths.extend(p for p in syntax if p not in paths)
    assert len(set(map(Path.resolve,paths)))==len(paths)
    return source,[str(p.relative_to(src)) for p in paths]


def production_source(work, source, paths):
    """Use the collection writer's Plan closure and linked kernel API."""
    group=src/'collections'
    parent=runpy.run_path(str(group/'oracle/linked.py'))['parent']
    source=parent(source,work)
    qualified=runpy.run_path(str(src/'params/oracle/style.py'))['qualified']
    if (src/'params/vendor/kernel_flat.lsrk').read_text()!=qualified():
        raise ValueError('params kernel projection changed')
    # Params already includes private, qualified copies of these two roots.
    # Check all transitive declarations before sharing that implementation.
    from cli import declarations, normalized, reachable
    roots=('ks_scale_column','ks_scale_evaluate')
    def closure(path):
        body=reachable(joined(path).expandtabs(2),roots)
        return {key:normalized(text) for key,text in declarations(body)[1].items()}
    api=group/'vendor/kernel/style/api.lsrk'
    if closure(src/'params/vendor/kernel_api.lsrk')!=closure(api):
        raise ValueError('params and collections use different kernel scale implementations')
    header,body=source.split('\n',1)
    assert header.startswith('from "api.lsrk" import ')
    imports=header.partition(' import ')[2].split(', ')
    assert set(roots)<=set(imports) and all('fn '+name+'(' in body for name in roots)
    header='from "api.lsrk" import '+', '.join(k for k in imports if k not in roots)
    return import_records(header+'\n'+body),[*paths,str(api.relative_to(src))]

def stamp(path):
    if not path.is_file():
        return None
    metadata = path.stat()
    return metadata.st_ino, metadata.st_mtime_ns, metadata.st_ctime_ns


def target_report(path, previous, laser, group):
    """Report emitted directly under the Cargo target by this invocation."""
    if not path.is_file() or stamp(path) == previous:
        return None
    report = json.loads(path.read_text())
    if not all(report.get(k) for k in ('rung1', 'rung2', 'rung3')):
        return None
    source = path.with_name('nav.lsrk' if group.name=='warnings_navigation' else group.name+'.lsrk')
    inputs={}
    if group.name=='term':
        digest=report['rung1'].get('sha256')
    elif group.name=='expressions':
        digest=report.get('source_sha256')
        modules=report.get('modules_sha256',{})
        if not modules or modules.get(source.name)!=digest:
            return None
        for name,value in modules.items():
            if Path(name).name!=name or not name.endswith('.lsrk'):
                return None
            inputs[path.with_name(name)]=value
        inputs[group/'oracle/vectors.tsv']=report.get('vectors_sha256')
        inputs[group.parent/'types.lsrk']=modules.get('types.lsrk')
    else:
        digest=report.get('joined_sha256')
        inputs[group/'oracle/vectors.tsv']=report.get('vectors_sha256')
        if group.name=='transforms':
            inputs[group.parent/'types.lsrk']=report.get('types_sha256')
        else:
            assert group.name=='warnings_navigation'
            inputs[group/'oracle/stock.tsv']=report.get('stock_sha256')
    inputs[source]=digest
    for file,value in inputs.items():
        if not file.is_file() or value!=hashlib.sha256(file.read_bytes()).hexdigest():
            return None
    if report.get('compiler_sha256') != hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest():
        return None
    return report


def sites_campaign_matches(folder,report,archived):
    if report['source_sha256']!=archived['source_sha256']:
        return False
    campaign=archived['rung2']['kmutate']
    rows=campaign['results']
    if set(rows)!=set(entries(folder,'sources.txt')):
        return False
    with (folder/'mutation-survivors.tsv').open() as manifest:
        exceptions=list(csv.DictReader(manifest,delimiter='\t'))
    return (all(e['file'] in rows and e['reason'].strip() for e in exceptions)
            and all(row['survived']==sum(e['file']==name for e in exceptions)
                    and row['refused']+row['survived']==campaign['maximum_per_file']
                    for name,row in rows.items()))


def stage_groups(work):
    stage=work/'stage/contract/lower'
    shutil.copytree(src,stage,ignore=shutil.ignore_patterns('__pycache__'))
    # term/check.sh audits its base copies with the snapshot publisher's
    # read-only refresh command. Keep the helper and snapshots together.
    base=src.parents[1]/'base'
    staged_base=stage.parents[1]/'base'
    shutil.copytree(base/'snapshot',staged_base/'snapshot')
    shutil.copyfile(base/'refresh.py',staged_base/'refresh.py')
    # Params compares its vendored numbers with the exact upstream
    # files. Stage that independent source alongside the base snapshots.
    for rel in entries(src/'params','vendor.txt'):
        path=Path(rel)
        assert path.parent==Path('vendor/num') and path.suffix=='.lsrk',rel
        target=stage.parents[1]/'num'/path.name
        target.parent.mkdir(exist_ok=True)
        shutil.copyfile(src.parents[1]/'num'/path.name,target)
    return stage


@contextmanager
def group_output(target, name):
    # Some group drivers use a fixed workspace inside the Cargo target.
    # Hold the lock until the corresponding evidence has been read.
    with (target/('.lower-'+name+'.lock')).open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        yield


def check(run,work,laser):
    results={}
    failures=[]
    source,paths=assemble()
    # Each writer owns their evidence. Stage an immutable input snapshot
    # and require fresh output in the working copy of every group.
    stage=stage_groups(work)
    outputs={'term':'lower_term/evidence.json','transforms':'transforms/final/evidence.json',
             'warnings_navigation':'wn/evidence.json','expressions':'lower_expressions/evidence.json'}
    for original in groups():
        folder=stage/original.name
        if folder.name=='foundation':
            continue
        if not (folder/'check.sh').is_file():
            if sources(folder):
                failures.append(folder.name+' has sources but no check.sh')
            continue
        target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
        with group_output(target,folder.name):
            evidence=folder/'evidence.json'
            # Term reads the previous campaign to carry unchanged files.
            # Its pass condition is a new, independently stamped target report.
            if folder.name!='term':
                evidence.unlink(missing_ok=True)
            if folder.name in outputs:
                output=target/outputs[folder.name]
                previous=stamp(output)
            print('Checking',folder.name,flush=True)
            # These groups link their standalone probes with rustc -C lto=thin.
            # Their release dependencies must retain LLVM bitcode as well.
            profile=[]
            if folder.name in ('term','params'):
                profile=['env','CARGO_PROFILE_RELEASE_LTO=thin']
            if folder.name=='collections':
                # This group's rustc wrapper adds --extern to contract_lower
                # outside Cargo's own dependency graph. Isolate that graph
                # from libraries compiled by the other groups' adapters.
                profile=['env','CARGO_TARGET_DIR='+str(work/'collections-target')]
            # The sites core mode runs the complete checks apart from
            # generating another random campaign on unchanged K.
            args=['core'] if folder.name=='sites' else []
            cmd=[*profile,'bash','check.sh',*args]
            if 'LANE_ROOT' in os.environ:
                cmd=['bash','-c','source "$LANE_ROOT/lane-env.sh" && exec "$@"','lower',*cmd]
            p=run(*cmd, cwd=folder, log='group_'+folder.name,success=False)
            command=' '.join([*profile,folder.name+'/check.sh',*args]).replace(str(work),'$BUILD')
            results[folder.name]=dict(command=command,status=p.returncode)
            if not p.returncode:
                if folder.name in outputs:
                    report=target_report(output,previous,laser,folder)
                else:
                    report=json.loads(evidence.read_text()) if evidence.is_file() else None
                if report:
                    if folder.name=='sites':
                        archived=json.loads((original/'evidence.json').read_text())
                        campaign=archived['rung2']['kmutate']
                        results[folder.name]['archived_mutations']=campaign
                        if not sites_campaign_matches(original,report,archived):
                            failures.append('sites mutation archive differs from the checked source or file list')
                    results[folder.name]['evidence']=report
                else:
                    failures.append(folder.name+' check wrote no fresh matching evidence')
            if p.returncode:
                print(p.stdout[-1800:],flush=True)
                failures.append(folder.name+' check failed')
    report=build_join(run,work,laser,source,paths)
    report.update(groups=results,failures=failures)
    (work/'combined.json').write_text(json.dumps(report,indent=2)+'\n')
    return report


def release_commands(laser, *, emit_abi):
    """Both the fleet build and the full check compile the same production module."""
    native=[laser,'build','combined.lsrk','--release','--lean','--static-lib','libcombined.a']
    if emit_abi:
        native.extend(['--emit-abi','combined_abi'])
    wasm=[laser,'build','combined.lsrk','--release','--lean','--target=wasm32',
          '--wasm-export','laser_cl_styles_fold_next','--wasm-export','laser_cl_styles_fold']
    return native,wasm


def record_commands(run, laser, commands):
    """Keep the executed order, including the complete record export list."""
    def recorded(*args, **kwargs):
        result=run(*args, **kwargs)
        argv=['laser' if arg==laser else str(arg).removeprefix(str(src)+'/') for arg in args]
        commands.append(shlex.join(argv))
        return result
    return recorded


def build_join(run,work,laser,source,paths):
    """Check record imports and compile the exact same joined library in both runs."""
    services=shared_checks(run,src,work,laser)
    commands=[]
    run=record_commands(run,laser,commands)
    records,fields=probe(src,work)
    run(laser,'build','records.lsrk','--release','--lean','--static-lib','librecords.a',log='records_build')
    names=re.findall(r'^pub fn (test_cl_import_\w+)\(', (work/'records.lsrk').read_text(), re.M)
    output=parity_report(run(laser,'test','--json','records.lsrk',log='records').stdout,'records.lsrk',names)
    assert f'{records}/{records} passed' in output
    print(output.strip(),flush=True)
    print(portable(run,work,laser,records).strip(),flush=True)
    if assemble()!=(source,paths):
        raise SystemExit('joined sources changed during checks')
    source,paths=production_source(work,source,paths)
    (work/'combined.lsrk').write_text(source)
    verify=run(laser,'verify','combined.lsrk','--lean',log='combined_verify')
    approved,sites=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify.stdout).groups())
    native_cmd,wasm_cmd=release_commands(laser,emit_abi=True)
    run(*native_cmd,log='combined_build')
    shutil.copyfile(src/'oracle/dataset_motion.rs',work/'dataset_motion.rs')
    client=['rustc','--edition=2024','dataset_motion.rs','-L','.','-l','static=combined']
    run(*client,log='dataset_motion_build')
    motion=run('./dataset_motion',log='dataset_motion').stdout.strip()
    print(motion,flush=True)
    wasm=run(*wasm_cmd,log='combined_wasm').stdout
    wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm).groups())
    smoke=run('node',src/'oracle/combined.js',log='combined_node').stdout.strip()
    print(smoke,flush=True)
    print('Combined library',len(paths),'files, Lean',approved,'/',sites,flush=True)
    return dict(paths=paths,records=records,fields=fields,shared=services,
                wasm_approved=wa,wasm_residual=wt-wa,wasm_probe=smoke,motion_probe=motion,
                types_sha256=hashlib.sha256((work/'types.lsrk').read_bytes()).hexdigest(),
                commands=commands,
                source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                approved=approved,residual=sites-approved)
