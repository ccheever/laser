import os,re,subprocess
from pathlib import Path
cmd=['cargo','test','--offline','--locked','-p','exact-game-core','--lib','--','--test-threads=1','--nocapture',
     'looks::proof_tests::','restarts::tests::','present::machine_tests::retirement::',
     'present::prepare_tests::values::','present::prepare_tests::publication::','publish::limit_tests::']
def harvest(game,work):
    env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG='0',CARGO_TARGET_DIR=str(Path(os.environ['CARGO_TARGET_DIR']).resolve()/'looks-original'))
    log=work/'private.log'
    with log.open('w') as stream:
        subprocess.run(cmd,check=True,cwd=game,env=env,stdout=stream,stderr=subprocess.STDOUT)
    msg=log.read_text()
    rows=re.findall(r'fields=\d+ copied=\d+ bound=0 seed=\w+|retirement dead=\w+: \d+ caught panics, zero references, every copy dropped once|restores=\d+: summaries=\d+ capacity=\d+|incremental \w+ seed=\w+: scope_slots=\d+ lookups=\d+ page_probes=\d+ row_probes=\d+',msg)
    n=int(re.findall(r'test result: ok. (\d+) passed',msg)[-1])
    for prefix in cmd[cmd.index('--nocapture')+1:]:
        assert 'test '+prefix in msg,prefix
    for fault in ('CheckedCounters','CheckedLookups','CheckedPageProbes','CheckedRowProbes'):
        assert f'REFUSED {fault}: attempt to add with overflow' in msg
    assert re.search(r'REFUSED PublicationSerialBirth: .*declare it in one scope', msg)
    assert "clone failure" in msg
    for case in ('proof_clone_keeps_slots_holes_and_hidden_before',
                 'proof_compares_every_renderer_observable','seeded_repacked_clone_is_refused'):
        assert f'test looks::proof_tests::{case} ... ok' in msg
    return '\n'.join(rows)+'\n',n
if __name__=='__main__':
    print(harvest(Path(os.environ['RUST_TREE'])/'game',Path(os.environ['TMPDIR']))[0],end="")

def replay(records):
    for i,line in enumerate(records.splitlines()):
        if line.startswith("retirement"):
            dead,count=re.findall(r'dead=(\w+): (\d+)',line)[0]
            n=int(count) if dead=="true" else int(count)//2
            yield f'pub fn test_gc_looks_retirement_{i}() -> bool:'
            yield f'\treturn gc_looks_test_retirement(n: {n}, expected: {count}, dead: {dead})'
        if line.startswith("restores"):
            n,count,capacity=map(int,re.findall(r'\d+',line))
            yield f'pub fn test_gc_looks_summary_{i}() -> bool:'
            yield f'\treturn gc_looks_test_summary(n: {n}, count: {count}, capacity: {capacity})'
        if line.startswith("incremental"):
            name,seed=re.search(r'incremental (\w+) seed=(\w+)',line).groups()
            fault=['CheckedCounters','CheckedLookups','CheckedPageProbes','CheckedRowProbes'].index(name)
            scopes,lookups,pages,probes=re.findall(r'=(\d+)',line)
            yield f'pub fn test_gc_looks_scene_incremental_{i}() -> bool:'
            yield f'\treturn gc_looks_scene_incremental(fault: {fault}, checked: {seed}, scopes: {scopes}, lookups: {lookups}, pages: {pages}, probes: {probes})'
