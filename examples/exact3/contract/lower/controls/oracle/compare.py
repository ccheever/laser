from check import *
(work/'controls.lsrk').write_text(program())
run('native',laser,'build','controls.lsrk','--release','--lean','--static-lib','libcontrols.a','--emit-abi','abi',rung=1)
shutil.copy(here/'compare.rs',work)
run('link','rustc','--edition=2024','-O','compare.rs','-L','.','-l','static=controls')
print(run('compare','./compare',Path(sys.argv[1]).resolve()))
