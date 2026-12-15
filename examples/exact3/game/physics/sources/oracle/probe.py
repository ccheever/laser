"""Check the complete module's adapter with each K call skipped."""
import shutil, re
from overlay import root, work, game, crate

def probe(run):
    dest=crate/'examples/adapter_probe'
    dest.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(root/'adapter_probe.rs',dest/'main.rs')
    shutil.copyfile(work/'abi/ps.rs',dest/'bridge.rs')
    shutil.copyfile(root/'ordered_probe.rs',dest/'ordered_probe.rs')
    wire=(root/'wire.rs').read_text().split('fn vector',1)[1]
    (dest/'window_adapter.rs').write_text((root/'adapter/windows.rs').read_text()+'\nfn vector'+wire)
    run('cargo','rustc','--offline','--locked','--profile','dev','-p','exact-game-physics-sources',
        '--example','adapter_probe','--','-L',work,'-lstatic=ps',cwd=game)
    output=run('./debug/examples/adapter_probe',cwd=work.parent)
    print(output,flush=True)
    assert 'window adapter bypasses refused' in output
    totals=re.search(r'ordered index accepted (\d+) refused (\d+)',output)
    passed,refused=map(int,totals.groups())
    assert passed and refused and passed+refused==1_000_000
    return dict(accepted=passed,refused=refused,seed='0x511cb072')
