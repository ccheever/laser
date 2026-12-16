"""Check actual Rust-answer substitutions even when the boolean oracle passes."""
from run import work, abi, rust, run
from adapter.install import package
from guard_cases import probes
import sites, json, os, subprocess

sources=sites.read(work/'tree')
source=sources['publish']
stock=(rust/package/'src/publish.rs').read_text()
baseline=(work/'tree'/package/'publish-k/lib.rs').read_text()
ops={'ce_publish_delta','ce_publish_effect','ce_take_revision'}
results={}
for old,new in [('', ''),*sites.selector_faults(source,stock)]:
    installed=source.replace(old,new) if old else source
    name=next((op for op in ops if op in old),'positive')
    path=work/'selector.rs'
    path.write_text(baseline+'\nuse crate as k;\n'+probes(installed))
    run('rustc','--edition=2021','--test','-Awarnings',path,'-L',abi,
        '-lstatic=publish','-lstatic=view','-o',work/'selector')
    calls=work/'selector.calls'
    calls.unlink(missing_ok=True)
    test='native_and_drawing_guards'
    result=subprocess.run([work/'selector','--exact',test],env=dict(os.environ,CE_CALLS=str(calls)),
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    assert result.returncode==0 and 'test '+test+' ... ok' in result.stdout,result.stdout
    seen={line.split('\t')[1] for line in calls.read_text().splitlines()}
    assert seen==(ops-{name} if name in ('ce_publish_effect','ce_take_revision') else ops)
    try: sites.check(dict(sources,publish=installed))
    except ValueError: rejected=True
    else: rejected=False
    assert rejected==bool(old)
    results[name]=dict(observed=sorted(seen),rust_exit=result.returncode,rejected=rejected)
(work/'selector-faults.json').write_text(json.dumps(results,indent=2)+'\n')
