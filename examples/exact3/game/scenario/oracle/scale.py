"""Compile the exact overlaid feedback module at the stock optimizer level."""
from pathlib import Path
from adapter.overlay import overlay
from workspace import workspace

def measure(s,r,run,flags,ev):
    dest=workspace(s/'feedback-scale',r.parents[1])
    overlay(dest/'src')
    # Rust resolves the module relative to this scratch source. Keep the
    # unchanged implementation and the stock probe in separate crates.
    src=s/'feedback_scale.rs'
    probe=Path('oracle/feedback_probe.rs').read_text()
    imports='use exact_game_scenario::{FeedbackChannel::*, FeedbackCoverage,'
    assert probe.count(imports)==1
    src.write_text('#[path="feedback-scale/workspace/game/scenario/src/feedback.rs"] mod feedback;\n'+
                   'use feedback::{FeedbackCoverage,FeedbackChannel::*};\n'+probe.replace(imports,'use exact_game_scenario::{'))
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=scenario_k','-O',
        s/'abi/sc.rs','-L',s,'-lstatic=sc','-o',s/'libscale.rlib',cwd=r)
    run('rustc',*flags,src,'-L',s,'--extern','scenario_k='+str(s/'libscale.rlib'),'-o',s/'scale',cwd=r)
    samples={}
    for name,binary in [('stock',s/'stock-feedback'),('k',s/'scale')]:
        lines=run(binary,'scale').splitlines()
        samples[name]=[dict(zip(('causes','answered','comparisons','record_ns','report_ns'),map(int,x.split()))) for x in lines]
    a,b=samples.values()
    assert a and [x['causes'] for x in a]==[x['causes'] for x in b]
    assert all(x['answered']==x['causes'] for x in a+b)
    ev['feedback_scaling']=samples
    print('Distinct feedback causes',samples,flush=True)
