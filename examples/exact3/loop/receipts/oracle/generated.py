"""Isolate the pinned parsers. Only process capture and object loading are doubles."""
from check import *
def extract(s, name):
    start=s.index("fn "+name)
    return s[start:s.index("\n}",start)+2]+"\n"

def prepare():
    src=tree/"loop/src"
    rust=(src/"receipt.rs").read_text()
    hourly=(src/"hourly/artifacts.rs").read_text()
    hist=(src/"receipt/history.rs").read_text()
    (work/"history_ref.rs").write_text(hist.replace("use serde::{Deserialize, Serialize};","").replace(", Serialize, Deserialize","")+
        "\npub(super) fn unpack(h: History) -> Vec<(String,String,[String;2],[String;2])> { h.0.into_iter().map(|c| (c.cause.path,c.cause.commit,c.old,c.new)).collect() }")
    (work/"original.rs").write_text(extract(rust,"cargo_packages")+extract(rust,"partial")+
        'mod hourly { pub mod artifacts { pub(crate) '+extract(hourly,"option_values")+'} }\n'+
        next(x for x in rust.splitlines() if x.startswith("const CONTROL_PATHS"))+'\n'+
        next(x for x in (src/"units.rs").read_text().splitlines() if "const SETTINGS:" in x))
    shutil.copy("oracle/generate.rs",work)
    run(["rustc","--edition=2021","-O","generate.rs","-L",".","-lstatic=receipts"])
def generated(record=False):
    prepare()
    fixed=run(["./generate","fixed"])
    path=Path("oracle/grammar.tsv")
    if record: path.write_text(fixed)
    assert path.read_text()==fixed
    return json.loads(run(["./generate"]))
if __name__=="__main__":
    print(generated("record" in sys.argv))
