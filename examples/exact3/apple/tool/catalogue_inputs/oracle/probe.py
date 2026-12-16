"""Compare the integrated adapter with the pinned vectors, then bypass one
forward at a time. The original library tests run without this probe."""
import json, os, re, subprocess
from pathlib import Path
import workspace as ws
from workspace import src,work,tool,copy

frames=[('actual','vectors'),('more','more'),('scope','scope'),('config','config')]
tests=['at_ci_probe_manifest','at_ci_probe_projection','at_ci_probe_storage','at_ci_reference','at_ci_more_reference','at_ci_scope_reference','at_ci_config_reference',
       'recipe_runner_tests::','at_ci_probe_outcomes','at_ci_probe_host','at_ci_probe_jobs','at_ci_probe_payload','at_ci_probe_batch','at_ci_probe_discovery','at_ci_probe_snapshot','at_ci_probe_walk','at_ci_probe_output','at_ci_stream_reference']

def instrument():
    # Wrap only the forwarding calls used in the adapter installed here.
    files=[src/f for f in ('catalogue.rs','catalogue_inputs.rs','catalogue_recipe_runner.rs','archive_recipes.rs','catalogue_recipe.rs')]
    text='\n'.join(p.read_text() for p in files+[tool/'src/at_ci.rs'])
    used=set(re.findall(r'\b(at_catalogue_\w+)\(',text))
    generated=(work/'abi/catalogue.rs').read_text()
    probes={}
    for sig,name,args,ty in re.findall(r'^(pub fn (at_catalogue_\w+)\((.*?)\) -> Result<(\w+), LaserError>) \{',generated,re.M):
        if name not in used: continue
        arguments=','.join(p.split(':')[0].strip() for p in args.split(','))
        zero="false" if ty=="bool" else "0"
        changed='!value' if ty=='bool' else 'if value==1 {2} else {1}'
        probes[name]=sig+'{\n'+f'if std::env::var("AT_CI_SKIP").as_deref()==Ok("{name}"){{return Ok({zero})}}\nlet value=ffi::{name}({arguments})?;\nif std::env::var("AT_CI_REPLACE").as_deref()==Ok("{name}"){{return Ok({changed})}}\nOk(value)\n'+'}\n'
    required=set(Path('oracle/forwards').read_text().splitlines())
    assert used==required,('missing or extra forwards',required-used,used-required)
    assert used==set(probes),(used-set(probes))
    return probes

def flags():
    env=os.environ.copy()
    env['AT_CI_STREAM']=str(work/'probe-stream.tsv')
    env.update(AT_CI_VECTORS=str(work/'actual.jsonl'),AT_CI_MORE=str(work/'more.jsonl'),
               AT_CI_SCOPE=str(work/'scope.jsonl'),AT_CI_CONFIG=str(work/'config.jsonl'))
    env.setdefault('CARGO_BUILD_JOBS','2')
    env.pop('AT_CI_SKIP',None)
    env.pop('SDKROOT',None)
    env.pop("AT_CI_REPLACE",None)
    return env

def observe(exe,name,mode="AT_CI_SKIP"):
    env=flags()
    if name: env[mode]=name
    (work/'probe-stream.tsv').unlink(missing_ok=True)
    for a,_ in frames:
        (work/(a+'.jsonl')).unlink(missing_ok=True)
    result=subprocess.run([exe,'--test-threads=1',*tests],cwd=tool,env=env,text=True,
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
    if result.returncode:
        if not name or 'FAILED' not in result.stdout:
            raise RuntimeError(result.stdout[-2000:])
        return 'assertion'
    if 'test result: ok.' not in result.stdout: raise RuntimeError(result.stdout[-1200:])
    if (work/'probe-stream.tsv').read_bytes()!=Path('oracle/stream.tsv').read_bytes(): return 'stream'
    for a,b in frames:
        if (work/(a+'.jsonl')).read_bytes()!=Path('oracle/'+b+'.jsonl').read_bytes(): return 'vectors'
    return 'pass'

def run():
    path=src/'catalogue_inputs.rs'
    bridge=tool/'src/at_ci.rs'
    body=path.read_bytes()
    old=bridge.read_bytes()
    probes=instrument()
    try:
        stream=Path('oracle/stream.rs').read_bytes().replace(b'Sha256::',b'ci::Stream::').replace(b'frame(',b'ci::frame(')
        harvest=Path('oracle/harvest.rs').read_bytes().replace(b'inputs.common=[3;32];',b'inputs.digests=ByteLoan::new(&[3;32]);')
        harvest=harvest.replace(b'source_groups(name,&roots,&owners)',b'source_groups(name,&SourceMap::new(&roots.iter().cloned().collect::<Vec<_>>(),&owners.iter().cloned().collect::<Vec<_>>()))')
        harvest=harvest.replace(b'inputs.bypass=bypass;',b'inputs.job=Discovery::open(bypass).rows;')
        harvest=harvest.replace(b'inputs.packages.get_mut("pkg").unwrap().hash',b'inputs.packages.hashes[0]').replace(b'inputs.targets.get_mut("device").unwrap().0',b'inputs.targets.hashes[0]')
        import manifest
        reference=manifest.original().replace('pub(super) fn root_manifest_input','fn reference_manifest')
        path.write_bytes(body+stream+harvest+Path('oracle/probe.rs').read_bytes()+reference.encode())
        bridge.write_bytes(old+b'\n'+''.join(probes.values()).encode())
        args=['cargo','test','--offline','--locked','--lib','-p','exact-apple-tool','--no-run','--message-format=json-render-diagnostics']
        with (work/'probe-build.log').open('w') as log:
            p=subprocess.run(args,cwd=copy,env=flags(),stdout=subprocess.PIPE,stderr=log,text=True)
        if p.returncode: raise RuntimeError((work/'probe-build.log').read_text()[-1500:])
        executables=[r['executable'] for r in map(json.loads,p.stdout.splitlines()) if r.get('executable') and r['target']['name']=='exact_apple_tool']
        exe,=executables
        assert observe(exe,None)=='pass'
        outcomes={}
        for name in sorted(probes):
            outcomes[name]=observe(exe,name)
            print(name,outcomes[name],flush=True)
        changed=set(re.findall(r"pub fn (at_catalogue_\w+)\(",Path("queue.lsrk").read_text()+Path("projection.lsrk").read_text()+Path("storage.lsrk").read_text()+Path("watch.lsrk").read_text()))
        changed.add('at_catalogue_manifest')
        assert changed<=set(probes)
        replacements={name:observe(exe,name,"AT_CI_REPLACE") for name in sorted(changed)}
        assert "pass" not in replacements.values(),replacements
        report=dict(replacements=replacements,command="python3 -B oracle/probe.py",generated_batches=2048,build=" ".join(args),bypasses=outcomes,
                    refused=sum(v!='pass' for v in outcomes.values()))
        (work/'probe.json').write_text(json.dumps(report,indent=2)+'\n')
        return report
    finally:
        path.write_bytes(body)
        bridge.write_bytes(old)

if __name__=='__main__':
    report=run()
    if report['refused']!=len(report['bypasses']): raise SystemExit(1)
