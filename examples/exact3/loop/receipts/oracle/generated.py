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
    # Keep the original parser and base-side filter. Capture each entry
    # at the call to load_control, before any table or object handling.
    loop=rust[rust.index("for entry in listing.split"):rust.index("inputs.load_control(root, path")]
    with (work/"original.rs").open("a") as f:
        f.write("""
fn reference_listing(listing: &str,side: usize)->Vec<Result<(&str,&str,&str),String>>{
    let mut rows=Vec::new();
    let status=(||->Result<(),String>{
        """+loop+"""
        rows.push(Ok((path,header[2],header[0])));
        }
        Ok(())
    })();
    if let Err(e)=status {rows.push(Err(e));}
    rows
}""")
    begin=rust.index("let mut links =")
    body=rust[begin:rust.index("let entries = &self.entries[path];",begin)]
    body+="let entries = &self.entries[path]; let values=&selected[path];\n"
    body+=rust[rust.index("if values.iter().any",begin):rust.index("Ok(parts)",begin)]
    with (work/"original.rs").open("a") as f:
        f.write("""use std::collections::BTreeSet;
impl Captured {
    fn expected(&self,unit:&Id,selected:BTreeMap<String,Vec<Option<String>>>)->Result<Vec<String>,String>{
        let mut parts=Vec::new();
        let names:Vec<_>=self.entries.keys().cloned().collect();
        """+body+"Ok(parts) } }")
    shutil.copy("oracle/generate.rs",work)
    shutil.copy("oracle/more.rs",work)
    run(["rustc","--edition=2021","-O","generate.rs","-L",".","-lstatic=receipts"])
def generated(record=False):
    prepare()
    fixed=run(["./generate","fixed"])
    parts="".join(s for s in fixed.splitlines(keepends=True) if s.startswith("v\t"))
    fixed="".join(s for s in fixed.splitlines(keepends=True) if not s.startswith("v\t"))
    part_path=Path("oracle/parts.tsv")
    if record: part_path.write_text(parts)
    assert parts and part_path.read_text()==parts
    extra="".join(s for s in fixed.splitlines(keepends=True) if s.startswith("l\t"))
    fixed="".join(s for s in fixed.splitlines(keepends=True) if not s.startswith("l\t"))
    extra_path=Path("oracle/listing.tsv")
    if record: extra_path.write_text(extra)
    assert extra_path.read_text()==extra
    path=Path("oracle/grammar.tsv")
    if record: path.write_text(fixed)
    assert path.read_text()==fixed
    return json.loads(run(["./generate"]))
if __name__=="__main__":
    print(generated("record" in sys.argv))
