import re
name="painter"
workspace="gpu"
packages=["exact-gpu-painter-web","exact-gpu-painter","exact-gpu-device"]
vendors={"painter/"+n:"gpu/painter/"+n for n in ["gpu","encode","resources","shaders"]}
def prefix(read):
    constants=[line for n in ["resources","shaders"] for line in read("painter/"+n).splitlines()
               if re.match(r"const gp_(MIB|HANDLE_STRIDE|STRIDE):",line)]
    return "\n".join(constants+[read("painter/encode").split("@export_abi\npub fn gp_group")[0],
                               read("painter/gpu").split("@export_abi\npub fn gp_sample_ink")[0]])
def reference(g,libs):
    for n,path in [("exact_gpu_painter_web","web/src/lib.rs"),("steps","tests/support/steps.rs")]:
        g["rustlib"](n,g["root"]/"gpu/painter"/path,libs,False)
def stock(g,libs):
    g["evidence"]["platform"]="cdylib test=false, no dependent. Parent step suite is a reference control."
    g["rustc"](g["root"]/"gpu/painter/tests/steps.rs",g["work"]/"control",libs,["--test"])
    g["tests"]("parent control",g["run"](g["work"]/"control"))
tests=[]
workload="turn law"
seeds=[("d.turns>=3","d.turns>=2"),("d.trim_turns==2 and","d.trim_turns==3 and"),
       ("d.submissions+=1","d.submissions+=2"),("d.pending+=1","d.pending+=2"),
       ("return 1\n","return 2\n"),("d.trim_submissions+=1","d.trim_submissions+=2")]
skip=("ffi::painter_steps(rows).unwrap()","999")

def supplement(g):
    g["cargo"]("build",["exact-gpu-painter-web"],"--target","wasm32-unknown-unknown")
    module=g["target"]/"wasm32-unknown-unknown/debug/exact_gpu_painter_web.wasm"
    g["counts"]["matching_wasm_calls"]=int(g["run"]("node","oracle/browser.mjs",module,g["work"]/"painter.wasm"))
    g["counts"]["rust_waits"]=1
