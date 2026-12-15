from pathlib import Path
import re,sys

def read(name):
    return Path(name+".lsrk").read_text()

def join(types):
    text=read("vendor/base/006/text")
    radix=read("vendor/base/006/radix")
    pull=read("vendor/base/006/pull")
    string=read("vendor/base/006/json")
    math=read("vendor/base/006/libm/integral")
    wire=read("vendor/core-eval/wire")
    plan=read("vendor/plan/sources")
    data=[Path(types).read_text(),
          next(l for l in read("vendor/plan/types").splitlines() if l.startswith("const PLAN_NONE:")),
          next(l for l in plan.splitlines() if l.startswith("const PLAN_RUNNER_OWNED_SOURCES:")),
          plan[plan.index("fn plan_semantics_words("):plan.index("@export_abi\npub fn plan_account_field")],
          text[text.index("pub fn base_scalar("):text.index("const BASE_PAIRS")],
          text[text.index("fn base_emit("):text.index("@export_abi\npub fn base_case")],
          text[text.index("pub fn base_encode_scalar("):text.index("// Deduplicate")],
          radix[:radix.index("@export_abi\npub fn base_padded")],
          pull[pull.index("// Default serde_json"):],
          string[string.index("fn base_unit("):string.index("// Escaping")],
          string[string.index("pub fn base_unquote("):],
          math[:math.index("@export_abi\npub fn base_roundeven")],
          next(l for l in read("vendor/core-eval/strings").splitlines() if l.startswith("const CE_BAD:")),
          *[l for l in wire.splitlines() if l.startswith("const CE_ARITY:")],
          wire[wire.index("pub fn ce_roster("):wire.index("fn ce_jump_op")],
          read("catalog").split("\n",1)[1]]
    data.extend(Path(p).read_text() for p in Path("join.txt").read_text().splitlines()[1:])
    data.append(read("generator"))
    data.append(read("diagnostics"))
    node=read("vendor/schema/node")
    data.extend(['const SC_NONE: u32=4294967295',
                 node[node.index("fn sc_length_spec("):node.index("@export_abi\nfn sc_length_keyword")],
                 read("vendor/paint/paint_field").split("@export_abi")[0]+
                 read("vendor/paint/paint_field").split("@export_abi")[1].replace("pub fn cp_field","fn cp_field"),
                 read("rules"),read("admission")])
    src="\n".join(data)
    names=re.findall(r"^(?:pub )?(?:fn|const|record|sum) (\w+)",src,re.M)
    assert len(set(names))==len(names)
    return src

if __name__=="__main__":
    print(join(sys.argv[1]))
