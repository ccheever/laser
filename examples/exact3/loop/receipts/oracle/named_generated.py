"""Use the exact map producer and both consumer expressions from the pin."""
from check import tree,work,run
import json,shutil

def generated_controls():
    src=tree/"loop/src"
    receipts=(src/"receipt.rs").read_text()
    units=(src/"units.rs").read_text()
    a=receipts.index("    pub(crate) fn changed_readers")
    b=receipts.index("\n}",a)
    c=units.index("&& controls",units.index("pub(crate) fn select("))+3
    d=units.index("\n        })",c)
    e=units.index("controls\n",d)
    f=units.index("\n            });",e)
    source="impl Fixture {\n"+receipts[a:b]+"\n}\n"
    source+="fn widen(controls: Option<&BTreeMap<String,Vec<bool>>>, p: &&String) -> bool {"+units[c:d]+"}\n"
    source+="impl Units { fn selected(&self, controls: Option<&BTreeMap<String,Vec<bool>>>, c: &String, index: usize, unit: &usize) -> bool {"+units[e:f]+"} }\n"
    from generated import extract
    source+=extract(receipts,"partial")
    source+=next(s for s in receipts.splitlines() if s.startswith("const CONTROL_PATHS"))+"\n"
    source+=next(s for s in units.splitlines() if "const SETTINGS:" in s)+"\n"
    (work/"named_ref.rs").write_text(source)
    shutil.copy("oracle/named_generate.rs",work)
    run(["rustc","--edition=2021","-O","named_generate.rs","-L",".","-lstatic=receipts"])
    result=json.loads(run(["./named_generate"]))
    assert min(result[k] for k in ("plan","changed_readers","choose"))>=1_000_000
    return result
