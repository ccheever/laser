import os,subprocess,json,shutil
from pathlib import Path

def compare(oracle,work,rust):
    cases=json.loads((oracle/'snapshot_cases.json').read_text())
    modules=sorted(set(k.split('::')[0] for k in cases))
    source=rust/'contract/cli/tests/it'
    lines=['#[path="'+str(source/'forma_serve.rs')+'"] mod forma_serve;']
    for m in modules:
        s=(source/(m+'.rs')).read_text()
        if m=='forma_params_scope':
            # Keep the supplemental work outside the measured interval.
            s=s.replace('let built = contract::compile_path(&path);','let built = ::contract::compile_path(&path);')
            s=s.replace('let took = cpu() - began;','let took = cpu() - began; crate::snapshot(&path, built.as_ref().err().map_or(&[],std::slice::from_ref));')
        if m=='forma_params_tools':
            s=s.replace('let out = Command::new(env!("CARGO_BIN_EXE_contract"))\n        .args(["forma", "check"])','crate::observe_design(&path); let out = Command::new(env!("CARGO_BIN_EXE_contract"))\n        .args(["forma", "check"])')
        if m=='forma_params':
            s+="\npub use ::contract::forma_params::AppParams;\n"
            s=s.replace('contract_syntax::fmt::format(', 'crate::capture_format!(')
        (work/(m+'.rs')).write_text(s+'\nuse crate::hook as contract;\n')
        lines.append('mod '+m+';')
    (work/'snapshots_mod.rs').write_text('\n'.join(lines)+'\n')
    if oracle!=work: shutil.copy(oracle/'snapshots.rs',work)
    args=(work/'levels.args').read_text().splitlines()
    for name,lib in json.loads((work/'snapshot_libs.json').read_text()).items():
        args+=['--extern',name+'='+lib]
    (work/'snapshots.args').write_text('\n'.join(['--edition=2021','--test','-Awarnings','snapshots.rs','-o','snapshots','-L','.','-lstatic=forma']+args[6:])+'\n')
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(rust/'contract/cli'),CARGO_BIN_EXE_contract=str(Path(os.environ["CARGO_TARGET_DIR"])/'debug/contract'),TMPDIR=str(work))
    subprocess.run(['rustc','@snapshots.args'],env=env,cwd=work,check=True)
    output=work/'snapshots.tsv'
    output.unlink(missing_ok=True)
    names=sorted(cases)
    assert names
    subprocess.run(['./snapshots','--exact','--test-threads=1',*names],cwd=work,env=env,check=True)

    observations={name:[] for name in names}
    for row in output.read_text().splitlines():
        name,tokens,errors,failed,strings=row.split('\t')
        assert int(tokens) or int(errors) or int(strings),name
        observations[name].append([int(tokens),int(errors),failed=='true',int(strings)])
    assert all(observations.values()) and observations==cases,observations
    return dict(cases=observations,snapshots=sum(map(len,observations.values())),
                columns=['parameters','diagnostics','load_failed','plan_strings'])
