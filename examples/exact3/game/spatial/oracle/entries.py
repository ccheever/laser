"""Pair each observed entry with a passing case, then disable just that binding.
Run the built test binary directly so this costs no Cargo rebuilds.
"""
from pathlib import Path
import os, re, subprocess, sys, json
out=Path(os.environ['dir'])
here=Path(os.environ['here'])
cases={}
for log in sys.argv[1:]:
    if log=='private/adapter.out':
        groups=['','private',str(out/'private/adapter/test'),(out/log).read_text()]
    else:
        groups=re.split(r'^ +Running (.*) \((.*)\)$',(out/log).read_text(),flags=re.M)
    for target,exe,body in zip(groups[1::3],groups[2::3],groups[3::3]):
        path=Path(exe).resolve()
        assert path.is_file(),path
        for name,output in re.findall(r'^---- (.+?) stdout ----\n(.*?)(?=^---- |^successes:|^test result:|\Z)',body,re.M|re.S):
            if 'entered game_' not in output:continue
            assert re.search('^test '+re.escape(name)+r'(?: - should panic)? \.\.\. ok$',body,re.M),name
            for entry in re.findall(r'^entered (game_\w+)$',output,re.M):
                cases.setdefault(entry,(path,name,log))
assert cases,'No entered binding in the positive trace'
# The example prints the same line as the stock driver before we disable its formatter.
assert (out/'digest-stock.txt').read_bytes()==(out/'digest-abi.txt').read_bytes()
cases['game_space_digest_line']=(out/'adapter-target/release/examples/digest_abi','digest_abi','example')
refused={}
for entry,(exe,name,log) in sorted(cases.items()):
    env=dict(os.environ,PORT_SKIP_ENTRY=entry,PORT_PROBE_ABORT='1',MUSIC_TRACE=str(out/'fault-edges'))
    if log=='migration.log':env['PORT_SMALL_PAGES']='1'
    argv=[exe] if log=='example' else [exe,name,'--exact','--nocapture']
    proc=subprocess.run(argv,env=env,capture_output=True,text=True,timeout=180)
    if proc.returncode!=87 or 'skipped '+entry not in proc.stderr:
        sys.exit(f'Bypass survived: {entry} {name} {proc.returncode} {proc.stderr[-500:]}')
    refused[entry]=name
declared=set()
for p in (here/'oracle/adapter').iterdir():
    if p.suffix in ['.rs','.patch']:
        code='\n'.join(s for s in p.read_text().splitlines() if not s.startswith('-'))
        declared.update(re.findall(r'\b(game_(?:space|music)_\w+)\s*\(',code))
assert set(refused)==declared,declared.symmetric_difference(refused.keys())
# Changing the roster requires a review even when a Rust replacement
# preserves every answer in the original test executable.
roster=here/'oracle/entries.txt'
assert sorted(declared)==roster.read_text().splitlines(),'Adapter entry list changed'
report=dict(declared=len(declared),observed=len(cases),refused=len(refused),
            unobserved=sorted(declared-cases.keys()),cases=refused)
(out/'entries.json').write_text(json.dumps(report,indent=2)+'\n')
print('Single-entry controls',len(refused),'of',len(declared),'adapter targets')
