"""Keep validated legacy sweeps. Every new sample starts in Pilot."""
import json, os, re, shlex
from pathlib import Path

def sample(original, module, directory, oracle, run, evidence, clean, **opts):
    import samples
    path=directory.parent/(module+'-audit.tsv')
    log=directory.parent/('audit_'+module+'.log')
    cache=path.with_suffix('.json')
    prior=json.loads(cache.read_text()) if cache.exists() else {}
    test=(directory/(module+'_test.lsrk')).read_text()
    names=re.findall(r'^pub fn (test_cli_\w+)\(\) -> bool:',test,re.M)
    assert names and len(names)==test.count('pub fn test_cli_')
    pilot=test+'pub fn cli_edits_fast() -> u32:\n'+''.join(
        f'  if not {name}(): return 1\n' for name in names)+'  return 0\n'
    (directory/(module+'_fast.lsrk')).write_text(pilot)
    fast=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
          'answer=$("$LASER" run '+module+'_fast.lsrk --entry cli_edits_fast) && [ "$answer" = 0 ]')
    inputs=samples.inputs
    legacy_hit=False
    def key(mod,d,root,command,**kw):
        nonlocal legacy_hit
        legacy=inputs(mod,d,root,command,**kw)
        if (prior.get('inputs')==legacy and path.exists() and log.exists()
                and prior.get('exact3_pin')==evidence['exact3_pin']
                and prior.get('table')==samples.digest(path) and prior.get('log')==samples.digest(log)
                and not os.getenv('CLI_FRESH_MUTATIONS')):
            legacy_hit=True
            return legacy
        return inputs(mod,d,root,command+fast+pilot+samples.digest(Path(__file__)),**kw)
    def launch(rung,name,args,**kwargs):
        return run(rung,name,[*args,'--fast',fast],**kwargs)
    samples.inputs=key
    try:
        table,output,entry=original(module,directory,oracle,launch,evidence,clean,**opts)
        if not legacy_hit and entry.get('reused'):
            entry['command']+=' --fast '+shlex.quote(fast)
        return table,output,entry
    finally:
        samples.inputs=inputs
