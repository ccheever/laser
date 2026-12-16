"""Independent holds check. Reuse the lead's K staging and vector format."""
import json
import os
from pathlib import Path
import sys

root = Path('holds')
here = root/'oracle'
rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve().parent/'holds-check'
work.mkdir(parents=True, exist_ok=True)
os.environ.setdefault('LANE_ROOT', str(work))
sys.path[0] = str(Path('oracle').resolve())
import run as driver
driver.work = work
from run import run, join, generate, laser, verify, report

def harvest():
    package = work/'oracle'
    package.mkdir(exist_ok=True)
    manifest = Path('oracle/Cargo.toml').read_text().split('[[bin]]')[0]
    manifest = manifest.replace('../../../../../../rust/', str(rust)+'/')
    (package/'Cargo.toml').write_text(manifest+'[[bin]]\nname="harvest"\npath="main.rs"\n')
    (package/'Cargo.lock').write_bytes(Path('oracle/Cargo.lock').read_bytes())
    (package/'main.rs').write_bytes((here/'harvest.rs').read_bytes())
    tests = rust/'game/store/tests'
    text = (tests/'fallback.rs').read_text()
    fixture = work/'fallback.rs'
    fixture.write_text(text[text.index('use exact_game_data'):text.index('#[test]')])
    os.environ['STORE_FALLBACK'] = str(fixture)
    os.environ['CARGO_TARGET_DIR']=str(work/'harvest-target')
    return run('cargo','run','--locked','--offline','--quiet',cwd=package)

def check():
    driver.phase='oracle'
    report['rustc']=run('rustc','--version').strip()
    raw=harvest()
    if sys.argv[1:]==['record']:
        (here/'presence.csv').write_text(raw)
    assert raw==(here/'presence.csv').read_text()
    tests, counts=generate(raw)
    source=join(['types.lsrk','shared/loan.lsrk',root/'presence.lsrk'])
    replay=join([here/'presence.lsrk'])+'\n'+'\n'.join(tests.values())
    unit=work/'presence.lsrk'
    unit.write_text(source+'\n'+replay)
    driver.phase='rung1'
    report['rung1']={target: verify(unit,target) for target in ['native64','wasm32']}
    driver.phase='rung2'
    def test(reject=False):
        result=json.loads(run(laser,'test',unit,'--json',reject=reject))
        assert all(e['status']=='complete' for e in result['entries'])
        assert result['failed' if reject else 'passed']==len(tests)
        return result['arms']
    arms=test()
    wasm=work/'presence.wasm'
    run(laser,'build',unit,'--target=wasm32','--release','--lean','-o',wasm)
    assert int(run('node','oracle/wasm.js',wasm))==len(tests)
    unit.write_text(source.replace('len: index+1','len: index')+'\n'+replay)
    test(True)
    report['rung2']=dict(arms=arms,vectors=counts,rejected=['empty row window'],wasm=len(tests))
    report['commands']=driver.steps
    (root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['rung2'])

if __name__=='__main__':
    check()
