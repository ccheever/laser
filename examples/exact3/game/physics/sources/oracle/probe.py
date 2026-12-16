"""Check the complete module's adapter with each K call skipped."""
import shutil, re
from overlay import root, work, game, crate

def probe(run):
    dest=crate/'examples/adapter_probe'
    dest.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(root/'adapter_probe.rs',dest/'main.rs')
    shutil.copyfile(work/'abi/ps.rs',dest/'bridge.rs')
    shutil.copyfile(root/'ordered_probe.rs',dest/'ordered_probe.rs')
    shutil.copyfile(root/'scaling.rs',dest/'scaling.rs')
    shutil.copyfile(root/'owned_probe.rs',dest/'owned_probe.rs')
    shutil.copyfile(root/'entry_probe.rs',dest/'entry_probe.rs')
    from skip import instrument
    instrument(dest/'bridge.rs')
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
    names=('n','order','pair_swaps','unique','intern','valid')
    times=[]
    for row in output.splitlines():
        if row.startswith('scaling_ns '):
            fields=row.split()[1:]
            assert len(fields)==len(names)
            times.append(dict(zip(names,map(int,fields))))
    assert [r['n'] for r in times]==[200,1000,4000,16000]
    import os,subprocess
    entries=re.findall(r'^@export_abi\npub fn (ps_\w+)\(', '\n'.join((root.parent/file).read_text() for file in ['owners.lsrk','frontier.lsrk']), re.M)
    assert entries and len(entries)==len(set(entries))
    driver=(root/'owned_probe.rs').read_text()
    assert set(entries)==set(re.findall(r'k::(ps_\w+)\(',driver))-{'ps_validate'}
    entries.append('ps_validate')
    extra=sorted(set(re.findall(r'k::(ps_\w+)\(', (root/'entry_probe.rs').read_text())))
    assert extra and not set(extra)&set(entries)
    refusals=[]
    for entry in entries+extra:
        result=subprocess.run([work.parent/'debug/examples/adapter_probe'],cwd=game,
            env=dict(os.environ,PS_SKIP=entry,PS_PROBE_ONLY='1'),text=True,capture_output=True)
        assert result.returncode==101 and 'assertion' in result.stderr,(entry,result.stderr)
        refusals.append(entry)
    return dict(owner_skips=refusals[:len(entries)],entry_skips=refusals[len(entries):],travel=int(re.search(r'travel comparisons (\d+)',output)[1]),scaling_ns=times,accepted=passed,refused=refused,seed='0x511cb072')
