"""Instrument successful FFI returns in scratch. Prove each skip is detected."""
import json
import os
from pathlib import Path
import re
import subprocess as sp

out=Path.cwd()
here=Path(__file__).resolve().parent
abi=out/'abi/frames.rs'
src=abi.read_text()
names=re.findall(r'^pub fn (gc_(?:frames_\w+|read_contains|sim_seed_present))\(',src,re.M)
assert names and len(names)==len(set(names))
for name in names:
    start=src.index('pub fn '+name+'(')
    stop=src.index('\n}',start)
    fn=src[start:stop]
    assert 'laser_'+name+'(' in fn
    observed=fn.replace('    Ok(out_ret)', '''    static SEEN: std::sync::Once = std::sync::Once::new();
    SEEN.call_once(|| {
        if let Some(dir) = std::env::var_os("FRAME_CALLS") {
            std::fs::write(std::path::Path::new(&dir).join("NAME"), b"called").unwrap();
        }
    });
    Ok(out_ret)'''.replace('NAME',name))
    assert observed!=fn
    src=src.replace(fn,observed)
(out/'observed.rs').write_text(src)
probe=src
for name in names:
    marker='    let st = unsafe { laser_'+name+'('
    assert probe.count(marker)==1
    probe=probe.replace(marker,'    if std::env::var("SKIP_ENTRY").as_deref()==Ok("'+name+'") { return Ok(out_ret); }\n'+marker)
(out/'skip.rs').write_text(probe)
env=dict(os.environ,FRAME_ABI=str(out/'skip.rs'))
env.pop('FRAME_CALLS',None)
env.pop('SKIP_ENTRY',None)
sp.run(['rustc','--edition=2021','-Lnative=.','-lstatic=frames',here/'probes.rs'],env=env,check=True)
sp.run(['./probes'],env=env,check=True)
for name in names:
    p=sp.run(['./probes'],env=dict(env,SKIP_ENTRY=name),capture_output=True,text=True)
    assert p.returncode and 'assertion' in p.stderr,(name,p.stderr)
(out/'skips.json').write_text(json.dumps(names))
print(len(names),'early returns refused')
