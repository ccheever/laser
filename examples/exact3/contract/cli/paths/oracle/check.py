import json
import re
import runpy
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (audit, evidence, failures, finish, laser, oracle, repo,
                          run, rust, rustc, target, wasm_replay, work)


def check_root():
    for name in ['root_cases.rs','root_test.in','root.tsv','replay.py']:
        shutil.copyfile(oracle / name, work / name)
    inputs = run(2,'prepare',['python3',oracle/'prepare.py'])
    match = re.search(r"SDK build inputs (\d+) (.+)",inputs)
    assert match and int(match[1])==len(match[2].split())
    evidence["rungs"]["2"][-1].update(sdk_builds=match[2].split())
    run(2,'compile_vectors',['rustc','--edition=2024','root_cases.rs','-o','vectors'])
    rows = run(2,'vectors',['./vectors'])
    assert rows==(oracle/'root.tsv').read_text() and rows, 'changed SDK transcripts'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate',['python3','replay.py'])
    run(2,'replay_root',[laser,'test','root_test.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==(work/'root_test.lsrk').read_text().count('pub fn test_cli_')
    rustc('root_cases','sweep','--cfg','sweep','-L','native=.','-l','static=root')
    env = dict(EXACT_ROOT=str(work/'root.tsv'))
    run(2,'control',['./sweep','control'],**env)
    for name in ('sdk_root','find_for_executable'):
        text = run(2,'bypass_'+name,['./sweep',name],exits=(7,),**env)
        assert text.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'generated_root',['./sweep'])
    match = re.search(r'seed (\w+) root (\d+) refused (\d+)',text)
    assert match and int(match[2])>=1_000_000 and 0<int(match[3])<int(match[2])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),refused=int(match[3]))

def check_policy():
    for name in ['policy_cases.rs','policy_test.in','policy.tsv','policy_replay.py','read_cases.rs']:
        shutil.copyfile(oracle / name, work / name)
    shutil.copyfile(oracle/'adapter/workspace_policy.rs',work/'workspace_adapter.rs')
    deps = ('exact_filesystem',)
    rustc('policy_cases','policy_vectors','-A','dead_code',deps=deps)
    rows = run(2,'policy_answers',['./policy_vectors'])
    assert rows==(oracle/'policy.tsv').read_text() and rows, 'changed policy vectors'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_policy',['python3','policy_replay.py'])
    run(2,'replay_policy',[laser,'test','workspace_policy_test.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==(work/'workspace_policy_test.lsrk').read_text().count('pub fn test_cli_')
    rustc('policy_cases','policy_sweep','--cfg','sweep','-A','dead_code','-L','native=.','-l','static=workspace_policy',deps=deps)
    run(2,'control_lexical',['./policy_sweep','control'])
    text = run(2,'bypass_lexical',['./policy_sweep','lexical'],exits=(7,))
    assert text.strip()=='mismatch lexical'
    evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'generated_policy',['./policy_sweep'])
    match = re.search(r'seed (\w+) policy (\d+) errors (\d+) canonicalize (\d+) invalid (\d+)',text)
    assert match and int(match[2])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),refused=int(match[3]),
                                    canonicalize=int(match[4]),malformed=int(match[5]))
    run(1,'join_filesystem',['python3',oracle/'directory.py','join'])
    run(1,'verify_filesystem',[laser,'verify','fs.lsrk','--lean'])
    run(1,'build_filesystem',[laser,'build','fs.lsrk','--release','--lean','--emit-abi','abi',
                               '--static-lib','libkfilesystem.a'])
    run(2,'stage_filesystem',['python3',oracle/'directory.py','stage'])
    for name in ('workspace_adapter.rs','policy_fault.rs'):
        body=(work/name).read_text()
        assert body.count('use exact_filesystem::Directory;')==1
        (work/name).write_text(body.replace('use exact_filesystem::Directory;',
                                'use crate::cli_fs as exact_filesystem;\nuse crate::cli_fs::Directory;'))
    rustc('read_cases','read_cases','-L','native=.','-l','static=read','-l','static=walk',
          '-l','static=workspace_policy',deps=(*deps,'libc'))
    run(2,'control_workspace',['./read_cases','control'])
    for name in (work/'entries.txt').read_text().splitlines():
        text = run(2,'bypass_'+name,['./read_cases',name],exits=(7,))
        assert text.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    trace=work/'directory.trace'
    trace.unlink(missing_ok=True)
    text = run(2,'workspace',['./read_cases'],FS_TRACE=str(trace))
    assert trace.stat().st_size>0, 'no K directory requests'
    evidence['rungs']['2'][-1].update(directory_trace_bytes=trace.stat().st_size)
    match = re.search(r'workspace comparisons (\d+)',text)
    assert match and int(match[1])>0
    evidence['rungs']['2'][-1].update(comparisons=int(match[1]))



def check_virtual():
    for name in ['virtual.rs','virtual.tsv','read_test.in','walk_test.in','virtual_replay.py']:
        shutil.copyfile(oracle / name, work / name)
    deps = ('exact_filesystem',)
    rustc('virtual','virtual_vectors',deps=deps)
    rows = run(2,'virtual_answers',['./virtual_vectors'])
    assert rows==(oracle/'virtual.tsv').read_text() and rows, 'changed directory vectors'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_virtual',['python3','virtual_replay.py'])
    for name in ('read','walk'):
        path = name+'_test.lsrk'
        run(2,'replay_'+name,[laser,'test',path])
        assert evidence['rungs']['2'][-1]['passed']==(work/path).read_text().count('pub fn test_cli_')
    rustc('virtual','virtual_sweep','--cfg','sweep','-L','native=.','-l','static=read','-l','static=walk',
          '-l','static=workspace_policy',deps=deps)
    text = run(2,'generated_io',['./virtual_sweep'])
    match = re.search(r'seed (\w+) read_walk (\d+) errors (\d+) truncated (\d+) invalid (\d+)',text)
    assert match and int(match[2])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),refused=int(match[3]),
                                    truncated=int(match[4]),malformed=int(match[5]))


def check_exports():
    for name in ['exports.rs','exports.tsv','exports_test.in','export_replay.py']:
        shutil.copyfile(oracle / name, work / name)
    deps = ('serde_json',)
    rustc('exports','export_vectors','-A','dead_code',deps=deps)
    rows = run(2,'export_answers',['./export_vectors'])
    assert rows==(oracle/'exports.tsv').read_text() and rows, 'changed export vectors'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_exports',['python3','export_replay.py'])
    run(2,'replay_exports',[laser,'test','exports_test.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==(work/'exports_test.lsrk').read_text().count('pub fn test_cli_')
    rustc('exports','export_sweep','--cfg','sweep','-L','native=.','-l','static=exports',deps=deps)
    run(2,'control_exports',['./export_sweep','control'])
    for name in ('export','entry','package_entry','package_subpath','namespace'):
        text = run(2,'bypass_'+name,['./export_sweep',name],exits=(7,))
        assert text.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'generated_exports',['./export_sweep'])
    match = re.search(r'seed (\w+) documents (\d+) values (\d+) missing (\d+) errors (\d+)',text)
    assert match and int(match[3])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),values=int(match[3]),
                                    missing=int(match[4]),malformed=int(match[5]))


def check_manifest(module):
    driver = 'glob' if module=='glob' else 'manifest_cases'
    files = [driver+'.rs',module+'.tsv',module+'_replay.py']
    if module=='manifest':
        files.append('manifest_test.in')
    for name in files:
        shutil.copyfile(oracle / name, work / name)
    deps = ('serde_json','glob')
    rustc(driver,module+'_vectors',deps=deps)
    rows = run(2,module+'_answers',['./'+module+'_vectors'])
    assert rows==(oracle/(module+'.tsv')).read_text() and rows, 'changed '+module+' vectors'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_'+module,['python3',module+'_replay.py'])
    path = module+'_test.lsrk'
    run(2,'replay_'+module,[laser,'test',path])
    assert evidence['rungs']['2'][-1]['passed']==(work/path).read_text().count('pub fn test_cli_')
    rustc(driver,module+'_sweep','--cfg','sweep','-L','native=.','-l','static='+module,deps=deps)
    text = run(2,'generated_'+module,['./'+module+'_sweep'])
    pattern = r'glob (\d+) include (\d+) exclude (\d+)' if module=='glob' else r'manifest (\d+) negative (\d+)'
    match = re.search(r'seed (\w+) '+pattern,text)
    assert match and int(match[2])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]))
    if module=='glob':
        evidence['rungs']['2'][-1].update(include=int(match[3]),exclude=int(match[4]))
    else:
        evidence['rungs']['2'][-1].update(negative=int(match[3]))


def check_missing():
    for path in ('missing_cases.rs','missing.tsv','missing_replay.py'):
        shutil.copyfile(oracle/path,work/path)
    run(2,'prepare_missing',['python3',oracle/'missing_prepare.py'])
    rustc('missing_cases','missing_vectors')
    rows=run(2,'missing_answers',['./missing_vectors'])
    assert rows==(oracle/'missing.tsv').read_text() and rows, 'changed missing-file keys'
    evidence['rungs']['2'][-1].update(cases=len(rows.splitlines()))
    run(2,'generate_missing',['python3','missing_replay.py'])
    run(2,'replay_missing',[laser,'test','missing_test.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==(work/'missing_test.lsrk').read_text().count('pub fn test_cli_')
    rustc('missing_cases','missing_sweep','--cfg','sweep','-L','native=.','-l','static=missing')
    text=run(2,'generated_missing',['./missing_sweep'])
    match=re.search(r'seed (\w+) missing (\d+) absent (\d+) invalid (\d+)',text)
    assert match and int(match[2])>=1_000_000 and 0<int(match[3])<int(match[2]) and int(match[4])>0
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),absent=int(match[3]),
                                    invalid_utf8=int(match[4]))


def build_schema():
    # Build the schema adapter separately from the original reference.
    directory=work/'local-schema'
    directory.mkdir(exist_ok=True)
    helper=oracle/'local_schema.py'
    run(1,'join_schema',['python3',helper],cwd=directory)
    run(1,'verify_schema',[laser,'verify','cli_local.lsrk','--lean'],cwd=directory)
    run(1,'build_schema',[laser,'build','cli_local.lsrk','--symbol-prefix','cli_local_',
        '--release','--lean','--static-lib','libcli_local.a','--emit-abi','abi'],cwd=directory)
    run(2,'schema_overlay',['python3',helper,'stage'],cwd=directory)
    run(2,'schema_bindings',['rustc','--edition=2021','--crate-name','schema_k','--crate-type=rlib',
        'abi/cli_local.rs','-Lnative=.','-lstatic=cli_local','-o','libschema_k.rlib'],cwd=directory)
    log=run(2,'schema_cargo',['cargo','rustc','--offline','--locked','--message-format=json',
        '-p','exact-module-schema','--lib','--','-L','dependency='+str(directory),
        '--extern','schema_k='+str(directory/'libschema_k.rlib'),'-C','metadata=cli_local_adapter'],
        cwd=directory/'schema-tree',CARGO_TARGET_DIR=str(directory/'target'),CARGO_PROFILE_DEV_DEBUG='0',
        RUSTFLAGS='-Cmetadata=cli_local_graph')
    args=runpy.run_path(str(helper))['arguments'](directory,log)
    (work/'schema.args').write_text('\n'.join(args)+'\n')
    return args


def check_resolution():
    for name in ('resolution_cases.rs','resolve_traces.rs','resolution.tsv','resolution_replay.py',
                 'package_test.in','resolve_test.in'):
        shutil.copyfile(oracle / name, work / name)
    deps = ('serde_json','glob','exact_filesystem','exact_module_schema')
    rustc('resolve_traces','resolver_vectors',deps=deps)
    rows = run(2,'resolution_answers',['./resolver_vectors'])
    assert rows==(oracle/'resolution.tsv').read_text() and rows, 'changed resolver transcripts'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_resolution',['python3','resolution_replay.py'])
    for module in ('resolve','package'):
        path = module+'_test.lsrk'
        run(2,'replay_'+module,[laser,'test',path])
        assert evidence['rungs']['2'][-1]['passed']==(work/path).read_text().count('pub fn test_cli_')
    schema=build_schema()
    rustc('resolution_cases','resolution_cases','-L','native=.','-l','static=package',
          '-l','static=missing','-l','static=overlay_lookup','-l','static=builtins',*schema,deps=deps)
    run(2,'control_resolver',['./resolution_cases','control'])
    for name in (work/'resolve_entries.txt').read_text().splitlines():
        text = run(2,'bypass_resolver_'+name,['./resolution_cases',name],exits=(7,))
        assert text.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'resolution_filesystem',['./resolution_cases'])
    match = re.search(r'resolver comparisons (\d+) refused (\d+)',text)
    assert match and 0<int(match[2])<int(match[1])
    evidence['rungs']['2'][-1].update(cases=int(match[1]),refused=int(match[2]))
    rustc('resolve_traces','resolver_sweep','--cfg','sweep','-L','native=.','-l','static=package','-l','static=missing','-l','static=overlay_lookup','-l','static=builtins',deps=deps)
    text = run(2,'generated_resolution',['./resolver_sweep'])
    match = re.search(r'seed (\w+) resolve (\d+) refused (\d+) io (\d+)',text)
    assert match and int(match[2])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),refused=int(match[3]),io=int(match[4]))


def check_assets():
    vectors = oracle/'asset/assets.tsv'
    shutil.copyfile(vectors,work/'assets.tsv')
    for name in ('assets.rs','asset_replay.py','asset_test.in'):
        shutil.copyfile(oracle/name,work/name)
    # The plan path predicate has a same-module no_alloc proof over
    # base_validate. Restore the unjoined base before mutation sampling.
    try:
        run(2,'prepare_assets',['python3',oracle/'asset_prepare.py'])
        rustc('assets','asset_vectors',deps=('contract_lower','contract_syntax','exact_plan',
                                            'exact_svg_file','serde_json'))
        rows = run(2,'asset_inputs',['./asset_vectors'])
        assert rows==vectors.read_text() and rows, 'changed asset transcripts'
        counts = {key:sum(line.startswith(key+'\t') for line in rows.splitlines())
                  for key in ('case','call','file','watch','parser','error','warning')}
        assert counts['case']==13 and counts['call']==29
        evidence['rungs']['2'][-1].update(cases=counts.pop('case'),observations=counts)
        run(2,'generate_assets',['python3','asset_replay.py'])
        run(2,'replay_assets',[laser,'test','asset_test.lsrk'])
        assert evidence['rungs']['2'][-1]['passed']==counts['call']
        wasm_replay('asset_wasm',('asset',))
    finally:
        shutil.copyfile(repo.parent/'vendor/base/text.lsrk',work/'text.lsrk')


def integrate():
    # A standalone group check uses the same full-suite runner as the
    # aggregate and installs only the paths modules.
    result = subprocess.run(['python3','-u','oracle/check.py','--suites','paths'],cwd=repo.parent)
    if result.returncode:
        failures.append('integration')
    path = target/'contract-check/suites.json'
    data = json.loads(path.read_text())
    assert data['integration_groups']==['paths'] and data['compiler_pin']==evidence['compiler_pin']
    evidence['rungs']['3']=data['rungs']['3']
    for k in ('integration_groups','integration_delta','integration_tmpdir','integration_target'):
        if k in data:
            evidence[k]=data[k]


def main():
    version = run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    evidence['rustc_version']=version
    assert version.split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    for path in [repo.parent/'shared.lsrk',*repo.glob('*.lsrk'),
                 *(repo.parent / 'vendor/base' / (n+'.lsrk') for n in ('fields','number','text','radix','json','pull'))]:
        shutil.copyfile(path, work/path.name)
    sys.path.insert(0,str(repo.parent/'shared/oracle'))
    for module in ('context','overlays','resolve_inputs','active_policy','policy_config'):
        path=repo.parent/'shared'/(module+'.lsrk')
        shutil.copyfile(path,work/path.name)
    from stage_session import stage_session
    stage_session(repo.parent,work)
    shutil.copyfile(repo.parent/'shared/missing_key.lsrk',work/'missing.lsrk')
    evidence['missing_key']=['shared/missing_key.lsrk','session/cx_keys.lsrk']
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib',
                   '--message-format=json'],cwd=rust)
    modules = ('root','workspace_policy','read','walk','exports','glob','manifest',
               'resolve','package','missing','overlay_lookup','builtins')
    for module in modules:
        run(1,'verify_'+module,[laser,'verify',module+'.lsrk','--lean'])
        run(1,'build_'+module,[laser,'build',module+'.lsrk','--release','--lean','--emit-abi','abi',
                               '--static-lib','lib'+module+'.a'])
    check_root()
    check_policy()
    check_virtual()
    check_exports()
    check_manifest('glob')
    check_manifest('manifest')
    check_missing()
    run(2,'replay_overlay_lookup',[laser,'test','overlay_lookup_test.lsrk'])
    run(2,'generate_builtins',['python3',oracle/'builtin_replay.py'])
    run(2,'replay_builtins',[laser,'test','builtins_test.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==3
    check_resolution()
    check_assets()
    for module in modules:
        wasm_replay(module+'_wasm',(module,))
    checks = evidence['rungs']['2']
    native = sum(r['passed'] for r in checks if r['name'].startswith('replay_'))
    wasm = sum(r['passed'] for r in checks if r.get('target')=='wasm32')
    assert native == wasm > 0, (native, wasm)
    for module in modules:
        audit(module)
    if not sys.argv[1:]:
        integrate()
    elif sys.argv[1:]!=['--group']:
        raise SystemExit('usage: ./check.sh')


finish(main)
