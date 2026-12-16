"""Run only fixed K vectors for the selected mutation target."""
from native import join, work, Path, sys
from sweep import wasm
import re

groups={
    "bindings":"path_table first_track path_keys",
    "kinds":"asset_kind",
    "types":"path_table slot_plan call_plan asset_kind",
    "calls":"slot_plan call_plan",
    "dispatch":"slot_plan call_plan",
    "development":"digits build_flags package_key assets_and_build qualified_errors",
    "list":"tracks extremes classified declarations sections list_order path_table first_track",
    "assets":"assets_and_build declarations fragments",
    "attributes":"attributes refusals",
    "data":"layout_guards declarations",
    "codec":"writer_errors malformed_container gdr_identity generated_0 generated_1",
    "evolve":"evolution_errors variant_plan evolve_capacity evolve_0 evolve_1",
}
def focused(name):
    sys.argv.append("small")
    if name.startswith("shared/"):
        from published import prepare,wasm as client_wasm,vectors
        dst=work/"shared"
        prepare(dst,False)
        src=dst/"client.lsrk"
        if name=="shared/gdr_core":
            src.write_text(Path("shared/core_test.lsrk").read_text()+vectors(Path("oracle/core_shapes.txt").read_text()))
        else:
            assert name=="shared/gdr_construct"
            src.write_bytes(Path("shared/construct_test.lsrk").read_bytes())
        return client_wasm(src,True)
    from meta import small
    from sweep import corpus
    full=name in ("codec","evolve")
    text=corpus() if full else small()
    wanted=set(groups[name].split())
    def choose(m):
        return m[0] if m[1] in wanted else ""
    text=re.sub(r'(?m)^(?:@export_abi\n)?pub fn test_(\w+)[^\n]*\n(?:\t[^\n]*\n|\n)*',choose,text)
    return wasm(join(work,full)+text)
if __name__=="__main__": focused(sys.argv[1])
