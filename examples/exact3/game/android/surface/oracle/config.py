name="surface"
workspace="game"
packages=[]
vendors={}
tests=[]
def prefix(read): return ""
workload="registry lookup"
seeds=[("factory: 1","factory: 2"),("greybox","greyboz"),("dst.len<","dst.len<="),("assets: false","assets: true")]
def stock(g,libs):
    # Android-only crate. A host cargo build has no InTree.
    g["evidence"]["platform"]="Android target unavailable. Registry constant evaluated with tagged factory types."
    g["env"]["TINY_TABLE"]=str(g["work"]/"table.rs")
    g["rustc"]("oracle/adapter/table.rs",g["work"]/"table",link=True)
    assert g["run"](g["work"]/"table")==g["stock"]
    g["counts"]["registry_comparison"]=1

def prepare_source(root,work,env):
    source=(root/"game/android/surface/src/lib.rs").read_text()
    table=source[source.index("const GAMES:"):source.index("fn window(")]
    (work/"table.rs").write_text(table)
    env["TINY_TABLE"]=str(work/"table.rs")
