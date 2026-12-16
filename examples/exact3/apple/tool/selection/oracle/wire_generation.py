"""Use the pinned free functions and the exact production adapter bodies."""
from pathlib import Path
import os
import json


def prepare(examples):
    here = Path(__file__).parent
    raw = (Path(os.environ['RUST_TREE'])/"apple/tool/src/selection.rs").read_text()
    a = raw.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) enum OriginCollection")
    b = raw.index("#[derive(Clone, Copy)]\nenum Registry",a)
    reference = raw[a:b]
    queries = (here/"adapter/queries.rs").read_text()
    def function(src, name, indent=""):
        start = src.index(indent+"pub(crate) fn "+name+"(")
        return src[start:src.index("\n"+indent+"}",start)+2+len(indent)]
    methods = [function(queries, name) for name in
               ("app_sources", "required_links", "swift_registry", "swift_origin_registry")]
    declaration = reference[:reference.index("impl OriginCollection")]
    origin = function((here/"adapter/origin_impl.rs").read_text(),"for_envelope","    ")
    examples.joinpath("at_wire_queries.in").write_text("""
use k as at_bridge;
mod wire_control {
    use exact_apple_tool::Result;
    use exact_engine_origin::{CollectionLinks,notebook_write_stamps};
    use exact_plan::collection::{Admission,CollectionPlan};
""" + reference + """
}
mod wire_candidate {
    use super::{RequiredLinks, ListFlag, RequestFlag, Result};
""" + declaration + "impl OriginCollection {\n"+origin+"\n}\n"+"\n".join(methods)+"\n}\n")
    corpus = []
    for line in Path("oracle/vectors.jsonl").read_text().splitlines():
        row = json.loads(line)
        if "origin_wire" in row and "Ok" in row["answer"]:
            corpus.append(bytes.fromhex(row["origin_wire"]))
    corpus.sort(key=len)
    if not corpus:
        raise RuntimeError("missing admitted collection envelopes")
    files = []
    for i, data in enumerate(corpus):
        filename = f"at_wire_{i}.bin"
        (examples/filename).write_bytes(data)
        files.append(f'include_bytes!("{filename}").as_slice()')
    (examples/"at_envelopes.in").write_text("["+",".join(files)+"]")
    (examples/"at_wire_generator.in").write_bytes((here/"wire_generated.rs").read_bytes())
