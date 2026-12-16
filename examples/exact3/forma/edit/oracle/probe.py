"""Run the unmodified implementations and the actual adapter side by side."""
import json
import os
from pathlib import Path
import re
import shutil
from prepare import codecs

# A failure must be a comparison mismatch on a live call, never a build
# error or a panic. These branches exist only in the scratch example.
# R9 per entry: each control makes one entry answer without K's answer.
# Where Rust's body takes the entry's own arguments, the control returns
# Rust's answer; a method of an adapter type, whose Rust body reads
# fields the adapter does not keep, answers with K's answers unchanged
# by the poison layer. The check requires the poisoned comparison of
# each entry to differ, and of each entry under its control not to.
RUST = {
    "fits": 'sizes.iter().try_for_each(|&n| u32::try_from(n).map(|_| ()).map_err(|_| vec![Diagnostic::new("forma-edit", "the edit exceeds the 32-bit storage limit", 1, 1)]))',
    "role_key": "crate::edit::role_key(roles, name)",
    "token_index": "crate::edit::token_index(design, roles, name)",
    "meta_word": "crate::edit::meta_word(key, value)",
    "valid": "crate::edit::valid(op)",
    "apply": "crate::apply(src, op, vocab)",
    "apply_all": "crate::apply_all(src, ops, vocab)",
    "apply_all_with": "crate::apply_all_with(src, ops, vocab, params)",
    "undo": "crate::undo(src, ops, vocab)",
    "stepped": "crate::edit::stepped(src, ops, vocab)",
    "stepped_all": "crate::edit::stepped_all(src, ops, vocab)",
    "batch_stepped": "crate::edit::batch::stepped(src, ops, vocab)",
    "batch_added": "crate::edit::batch::added(src, ops, vocab)",
    "batch_mixed": "crate::edit::batch::mixed(src, ops, vocab)",
}
SUSPENDED = {"is_dial", "set", "parse", "resolve"}


def bypasses(text, prefix, entries):
    def inject(m):
        label = prefix + m[1]
        early = {"role_key": "None", "meta_word": "String::new()", "is_dial": "false"}
        result = "None" if prefix else early.get(label, "Err(Vec::new())")
        entries.append(label)
        i = len(entries)
        if label in RUST:
            control = f'\nif crate::control({i}) {{ return {RUST[label]}; }}'
        else:
            assert label in SUSPENDED, label
            control = f'\nlet _control = crate::poison::Suspend::new({i});'
        return m[0] + f'\nif crate::skip({i}) {{ return {result}; }}' + control
    return re.sub(r'(?m)^\s*pub(?:\(crate\))? fn (\w+)\([^{}]+?\) -> [^{}]+?\{', inject, text)


POISON_INPUTS = 20000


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
    assert api.count("use laser_forma as k;") == 1
    api = api.replace("use laser_forma as k;", "use crate::poison as k;")
    assert set(entries) == set(RUST) | SUSPENDED, set(entries) ^ (set(RUST) | SUSPENDED)
    c.write(app / "poison.rs", (local / "poison.rs").read_text())
    candidate = "use crate::{Op,Edited,Design,Diagnostic,Vocab};\n" + codecs(local) + api
    candidate += "\npub(crate) mod batch {\n" + b + "\n}\n"
    c.write(app / "candidate.rs", candidate)
    wire = (local/"harvest.rs").read_text()
    helpers = wire[wire.index("fn blob("):wire.index("fn record(")]
    rows = "use crate::{Op,Diagnostic,Vocab};\n" + (local/"packet.rs").read_text()
    c.write(app / "stock_rows.rs", rows+helpers+(local/"guards.rs").read_text())
    c.write(app / "main.rs", (app / "lib.rs").read_text() + "\nmod candidate;\nmod stock_rows;\nmod poison;\n" +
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
    # Each entry's answer follows K's: with every K answer changed, the
    # entry differs from Rust. Each control, the entry answering without
    # K's answer, passes that comparison, so the check would fail on it.
    poisoned, controls = {}, []
    for i, name in enumerate(entries, 1):
        text = c.run(exe, "poison", name, "0", str(POISON_INPUTS), reject=True)
        assert text.startswith("DIFF "), (name, "follows no K answer", text[:300])
        poisoned[name] = int(text.split(" i=")[1].split()[0])
        text = c.run(exe, "poison", name, str(i), str(POISON_INPUTS))
        assert text.strip() == "control ok", (name, "control differs", text[:300])
        controls.append(name)
    c.stage["poisoned_entries"] = dict(entries=len(entries), differ=len(poisoned), first_difference_at=poisoned)
    c.stage["rust_answer_controls"] = dict(entries=len(entries), refused=len(controls),
        rust_body=sorted(n for n in controls if n in RUST),
        k_unchanged=sorted(n for n in controls if n in SUSPENDED))
    print("entries following K", len(poisoned), "controls the check refuses", len(controls), flush=True)
    totals = json.loads(c.run(exe, str(count), "0"))
    assert set(totals) == set(entries) | {"packet_utf8", "packet_tag"}
    assert all(n >= count for n in totals.values())
    c.stage["generated"] = totals
    print("generated", totals, flush=True)
    # Fields past 2^32 bytes on the entries that take them in parts.
    huge = json.loads(c.run(exe, "huge"))
    assert huge["compared"] == ["role_key", "token_index", "resolve", "set", "meta_word", "meta_word_quoted"], huge
    c.stage["past_2_32"] = huge
    print("past 2^32 bytes", huge, flush=True)
