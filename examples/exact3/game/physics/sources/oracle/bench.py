from overlay import root, work, game, crate, overlay
import os, shutil, resource
def bench(run):
    overlay()
    dest=crate/'examples'
    dest.mkdir()
    (dest/'abi').mkdir()
    shutil.copyfile(work/'abi/ps.rs',dest/'abi/ps.rs')
    for name in ['bench.rs','windows.bin']: shutil.copyfile(root/name,dest/name)
    os.environ['RUSTFLAGS']=os.environ.get('RUSTFLAGS','')+' -Lnative='+str(work)
    run('cargo','build','--offline','--locked','--release','-p','exact-game-physics-sources','--example','bench',cwd=game)
    # Measure this one process independently of Cargo and rustc.
    import subprocess, sys
    sample=subprocess.check_output([sys.executable,'-c',"""import subprocess,resource,sys
subprocess.run([sys.argv[1]],check=True)
print('combined_peak_rss_bytes=',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss*(1 if sys.platform=='darwin' else 1024))""",work.parent/'release/examples/bench'],text=True)
    print(sample)
