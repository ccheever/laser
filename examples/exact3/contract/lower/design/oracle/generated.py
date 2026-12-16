from stage import stage, lower, work, overlay, oracle
import os, re
from adapter.install import link

def generated(run):
    stage()
    src=lower/'src'
    with (src/'theme.rs').open('a') as f: f.write('\nmod design_packet;\n')
    (src/'theme/design_packet.rs').write_text((oracle/'reference.rs').read_text())
    with (src/'theme/scan.rs').open('a') as f: f.write('\n'+(oracle/'generated.rs').read_text())
    env=os.environ.copy()
    try:
        link(src,work)
        log=run('generated',['cargo','test','--offline','--locked','--release','-p','contract-lower','--lib',
            'theme::scan::design_generated','--','--exact','--nocapture'],overlay)
    finally:
        os.environ.clear()
        os.environ.update(env)
    valid,invalid,panics=map(int,re.search(r'DESIGN_GENERATED (\d+) (\d+) (\d+)',log).groups())
    assert valid>=1_000_000 and invalid>=1_000_000
    print('Generated',valid,'reference comparisons and',invalid,'invalid byte inputs',flush=True)
    return dict(seed=1121,comparisons=valid,invalid=invalid,read_oracle_panics=panics)
