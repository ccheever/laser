"""Replay the stock public import calls, including each budget boundary."""
import runpy
import re

theme = runpy.run_path("themes/oracle/cases.py")


def wrapped(folder, stem):
    body, names = theme["wrapped"](folder, stem)
    if stem != "import_pen":
        return body, names
    before, run = body.split("pub fn run(){")
    wrappers = []
    for entry in ("import_with", "import_within"):
        assert "pen::" + entry + "(" in before
        before = before.replace("pen::" + entry + "(", "observe_" + entry + "(")
        extra = ", limit:u64" if entry == "import_within" else ""
        limit = ", limit" if extra else ""
        wrappers.append(f"""
fn observe_{entry}(name:&str, text:&str, prefix:&str, d:&exact_forma::Design,
                    v:&exact_forma::Vocab{extra})
    -> Result<Import,Vec<exact_forma::Diagnostic>> {{
    let answer=pen::{entry}(name,text,prefix,d,v{limit});
    println!("call\\tpen::{entry}\\t{{:?}}",(name,text,prefix,d,v{limit},&answer));
    answer
}}
""")
    assert not re.search(r"pen::import\w*\(", before)
    return before + "".join(wrappers) + "pub fn run(){" + run, names


def compare(c, stock):
    theme["compare"](c, stock, ("import", "import_pen"), wrapped, "dtcg")
