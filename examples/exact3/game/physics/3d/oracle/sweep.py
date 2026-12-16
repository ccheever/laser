"""Build the current file from the sweep in its unmodified group and run every vector."""
import sys,os,re
from pathlib import Path
name=Path(sys.argv[2])
mutant=name.read_text()
os.chdir(sys.argv[1])
sys.path.insert(0,'oracle')
from check import root,build,laser,run,wasm_linker
from join import library
group=name.parent
probe=(group/'oracle/replay.lsrk').read_text()
if str(group)=='broad':
    helper=Path("bodies/oracle/replay.lsrk").read_text()
    probe=helper[:helper.index("fn p3_bt_state")]+helper[helper.index("fn p3_bt_input"):helper.index("fn p3_bt_properties")]+(group/"oracle/resident.lsrk").read_text()+"\n"+probe
groups=(group/'oracle/providers').read_text().split()+[str(group)]
base=library(groups=groups,extra=probe)
before=name.read_text()
assert base.count(before)==1
code=base.replace(before,mutant)+'\n'+probe
vec=group/'oracle/vectors.txt'
profile="--release" if sys.argv[3:]==["release"] else "--dev"
if profile=="--dev" and name.stem in {"tree","storage","list","query","nodes","resident","pages"}:
    # The first word on every tree trace is the optional-limit bit.
    # Omit the branches for non-tree vectors and keep the complete
    # reachable implementation, including all the direct boundary tests.
    # kmutate runs the complete release replay on any accepted edit.
    traces=[row for row in vec.read_text().splitlines() if row.startswith("tree ")]
    assert traces and all(int.from_bytes(bytes.fromhex(row.split()[1][:8]),"little") in (0,1) for row in traces)
    vec=build/'tree-vectors.txt'
    vec.write_text("\n".join(traces)+"\n")
    declarations={}
    pattern=r'(?m)^(?:pub )?(?:fn|record|const) (\w+)[^\n]*\n(?:\t[^\n]*\n|\n)*'
    for item in re.finditer(pattern,code):
        assert item[1] not in declarations,item[1]
        declarations[item[1]]=item[0].removeprefix('pub ')
    test=declarations['p3_probe_broad']
    first=test.index('\tif p3_tb_read(')
    tree=test.index('\tif not p3_tb_heap()')
    declarations['p3_probe_broad']='@export_abi\npub '+test[:first]+test[tree:]
    used={'p3_probe_broad'}
    while True:
        refs=set(re.findall(r'\b\w+\b',' '.join(declarations[x] for x in used)))
        more=refs.intersection(declarations)-used
        if not more: break
        used.update(more)
    code='\n'.join(v for k,v in declarations.items() if k in used)
(build/'sweep.lsrk').write_text(code)
wasm_linker()
run(laser,'build','sweep.lsrk','--target=wasm32','--lean',profile,'-o','sweep.wasm')
assert int(run('node',root/'oracle/group.mjs','sweep.wasm',vec.resolve(),'p3_probe_'+str(group)))==len(vec.read_text().splitlines())
