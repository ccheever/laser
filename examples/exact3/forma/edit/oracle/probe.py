"""Run the unmodified implementations and the actual adapter side by side."""
import json
import os
from pathlib import Path
import re
import shutil
from prepare import codecs

# A failure must be a comparison mismatch on a live call, never a build
# error or a panic. These branches exist only in the scratch example.
def bypasses(text, prefix, entries):
    def inject(m):
        label = prefix + m[1]
        early = {"role_key": "None", "meta_word": "String::new()", "is_dial": "false"}
        result = "None" if prefix else early.get(label, "Err(Vec::new())")
        entries.append(label)
        return m[0] + f'\nif crate::skip({len(entries)}) {{ return {result}; }}'
    return re.sub(r'(?m)^\s*pub(?:\(crate\))? fn (\w+)\([^{}]+?\) -> [^{}]+?\{', inject, text)


def run(c, stock, local, count, harvest=False):
    app = stock / "forma/examples/edit_probe"
    if app.exists():
        shutil.rmtree(app)
    shutil.copytree(stock / "forma/src", app)
    # Only widen visibility of three private reference functions in the
    # example copy. The control library and all its tests stay unchanged.
    batch = app / "edit/batch.rs"
    c.write(batch, batch.read_text().replace("pub(super) fn ", "pub(crate) fn "))
    edit = app / "edit.rs"
    c.write(edit, edit.read_text().replace("mod batch;", "pub(crate) mod batch;"))
    entries = []
    api = (local / "adapter/api.rs").read_text().split("#[cfg(test)]")[0]
    api = bypasses(api, "", entries)
    b = (local / "adapter/batch.rs").read_text()
    b = re.sub(r'(?m)^fn (stepped|added|mixed)\(', r'pub(crate) fn \1(', b)
    b = bypasses(b, "batch_", entries)
    assert len(entries) == len(set(entries)) and entries
    candidate = "use crate::{Op,Edited,Design,Diagnostic,Vocab};\n" + codecs(local) + api
    candidate += "\npub(crate) mod batch {\n" + b + "\n}\n"
    c.write(app / "candidate.rs", candidate)
    wire = (local/"harvest.rs").read_text()
    helpers = wire[wire.index("fn blob("):wire.index("fn record(")]
    rows = "use crate::{Op,Diagnostic,Vocab};\n" + (local/"packet.rs").read_text()
    c.write(app / "stock_rows.rs", rows+helpers+(local/"guards.rs").read_text())
    c.write(app / "main.rs", (app / "lib.rs").read_text() + "\nmod candidate;\nmod stock_rows;\n" +
            (local / "generated.rs").read_text())
    rlib = c.abi / "liblaser_forma.rlib"
    c.run("rustc", "--edition=2021", "--crate-type=rlib", "--crate-name=laser_forma", "-O",
          c.abi / "forma.rs", "-o", rlib)
    try:
        c.cargo(stock, "rustc", "-p", "exact-forma", "--example", "edit_probe", "--",
                "--extern", "laser_forma=" + str(rlib), "-Lnative=" + str(c.abi), "-lstatic=forma")
    finally:
        shutil.rmtree(app)
    # c.cargo builds under the runner's target directory.
    exe = Path(c.target_dir) / "release/examples/edit_probe"
    raw = c.run(exe,"guards").splitlines()
    got = "".join((len(s)//2).to_bytes(4,"little").hex()+s+"\n" for s in raw)
    assert raw
    if harvest:
        c.write(local/"guards.txt",got)
        print("recorded",len(raw),"guard vectors")
        return
    assert got == (local/"guards.txt").read_text(), "guard oracle drift"
    c.stage["guards"] = len(raw)
    assert c.run(exe, "0", "0").strip() == "control ok"
    for i, name in enumerate(entries, 1):
        text = c.run(exe, "0", str(i), reject=True)
        assert text.startswith("DIFF "), (name, text)
    c.stage["bypasses_refused"] = entries
    print("adapter early returns refused", len(entries), flush=True)
    totals = json.loads(c.run(exe, str(count), "0"))
    assert set(totals) == set(entries) | {"packet_utf8", "packet_tag"}
    assert all(n >= count for n in totals.values())
    c.stage["generated"] = totals
    print("generated", totals, flush=True)
