from pathlib import Path

def generate(here, game, compile_driver, run):
    source = game/"core/src"
    hier = (source/"hier.rs").read_text()
    links = hier[hier.rindex("#[derive",0,hier.index("pub(crate) struct Links")):hier.index("/// An entity the hierarchy places")]
    validate = (source/"hier/validate.rs").read_text()
    relation = validate[validate.index("pub(crate) fn relation"):validate.index("/// Checks every relation")]
    Path("original_relation.rs").write_text(links+relation)
    adapter = (here/"adapter/validate.rs").read_text()
    Path("candidate_relation.rs").write_text(adapter[adapter.index("pub(crate) fn relation"):adapter.index("pub(crate) fn check")])
    # The adapter's Data for Links and WorldMatrix, compiled as it stands,
    # with the debug assertions under which WorldMatrix derives Data.
    Path("candidate_codec.rs").write_text((here/"adapter/codec.rs").read_text())
    compile_driver("generate",extra=("-O","-C","debug-assertions=on","-Lnative="+str(Path.cwd()),"-lstatic=tree"))
    counts = run("./generate",save="generated.log").splitlines()
    result = {}
    assert len(counts)==4, counts
    for entry,line in zip(("decode","relation","codec","matrix"), counts):
        accepted, refused = map(int,line.split())
        assert accepted and refused and accepted+refused>=1_000_000
        result[entry]=dict(accepted=accepted,refused=refused)
    print(result,flush=True)
    return result
