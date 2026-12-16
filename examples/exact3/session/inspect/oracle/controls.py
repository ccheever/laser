"""Build stock substitutions at the real Rust entry points of the overlay.

An equality test cannot distinguish an implementation from its own oracle.
Check the reviewed caller bodies as well, including the helpers behind them.
Compile every negative control with rustc before counting its refusal.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

from adapter import install

files = {"cli/selection": install.selection, "lookup": install.lookup,
         "style": install.style, "studio_cli": install.studio}
lock = Path("oracle/adapter/entries.json")
function = re.compile(r"^( *)(?:pub(?:\(super\))? )?fn (\w+)\(", re.M)
binding = re.compile(r"\bk::((?:ses|cli)_\w+)")


def functions(source):
    for m in function.finditer(source):
        end = source.index("\n"+m[1]+"}", m.end()) + len(m[1])+2
        yield m[2], source[m.start():end]


def inventory(tree, src):
    entries = {}
    for name in files:
        original = dict(functions((tree/"session/src"/(name+".rs")).read_text()))
        staged = dict(functions((src/(name+".rs")).read_text()))
        for key, body in staged.items():
            if key not in original: continue
            if key == "studio": body += staged["board"]
            if key == "text": body += (src/"trace.rs").read_text()
            if key == "lookup": body += (src/"located.rs").read_text()
            if "parts::" in body: body += (src/"parts.rs").read_text()
            calls = sorted(set(binding.findall(body)))
            if calls:
                entries[name+"::"+key] = dict(calls=calls, sha256=hashlib.sha256(body.encode()).hexdigest())
    return entries


def substitute(name, key, source, stock, discard):
    original = dict(functions(stock))
    body = dict(functions(source))[key]
    answer = original[key]
    if key == "provenance":
        source += "\n"+original["development"].replace("fn development(", "fn stock_table(")+"\n"
        answer = answer.replace("development(r, None, None)", "stock_table(r, None, None)")
    if key == "development":
        # The new private interface includes nodes_at and owns the returned paths.
        answer = body[:body.index("{")+1]+"""
    let table = stock_table(r, sources, session)?;
    Ok(table.nodes_at(file, line, col).into_iter().map(|(id,at)|(id,at.clone())).collect())
}"""
        source += "\n"+original[key].replace("fn development(", "fn stock_table(")+"\n"
    if name == "cli/selection":
        source += "\nuse crate::api::selection::Absence;\n"+original["unavailable"]+"\n"
    if key == "text":
        source += "\nuse exact_style_api::{StyleOrigin, StyleRange};\n"+original["range"]+"\n"+original["origin"]+"\n"
    if discard:
        header = answer[:answer.index("{")+1]
        args = re.findall(r"\b(\w+)\s*:(?!:)",header.split("->")[0])
        callee = "discard_inspect"
        if "&self" in header: callee = "self."+callee
        args = ["selection.clone()" if key=="answer" and arg=="selection" else
                "session.as_deref_mut()" if arg=="session" else arg for arg in args]
        if "session.as_deref_mut()" in args:
            header = header.replace("session: Option", "mut session: Option")
        call = "\n        let _ = "+callee+"("+", ".join(args)+");\n"
        helper = body.replace("fn "+key+"(", "fn discard_inspect(", 1)
        answer = header+call+answer[answer.index("{")+1:]+"\n"+helper
    return source.replace(body, answer, 1)


def controls(tree, dest, section):
    work = dest/"overlay"
    expected = json.loads(lock.read_text())
    src = work/"session/src"
    actual = inventory(tree, src)
    assert actual == expected, "unreviewed change in the staged K callers"
    names = {entry for item in actual.values() for entry in item["calls"]}
    all_calls = set()
    for f in [*files, "trace", "parts", "located", "cli"]:
        all_calls.update(binding.findall((src/(f+".rs")).read_text()))
    assert names == all_calls and names, names ^ all_calls
    control = dest/"controls"
    control.mkdir(exist_ok=True)
    shutil.copytree(src, control/"src", dirs_exist_ok=True)
    cwd, env, args = json.loads((work/"compile.json").read_text())
    cmd = []
    for arg in args:
        if arg.startswith(("--json=", "--error-format=")): continue
        if arg.startswith("incremental="):
            assert cmd.pop() == "-C"
            continue
        if arg.startswith("--emit="): arg="--emit=metadata"
        if cmd and cmd[-1]=="--out-dir": arg=str(control)
        cmd.append(arg.replace(str(src),str(control/"src")))
    section["bindings"] = sorted(names)
    section["command"] = "rustc --emit=metadata (linked exact-session Cargo arguments, isolated out-dir)"
    print("Checking",len(actual),"entries with",len(names),"bindings",flush=True)
    for kind in ("skip", "discard"):
        refused = section[kind] = []
        for entry in actual:
            name, key = entry.split("::")
            rel = name+".rs"
            target = control/"src"/rel
            source = (src/rel).read_text()
            stock = (tree/"session/src"/rel).read_text()
            try:
                target.write_text(substitute(name,key,source,stock,kind=="discard"))
                subprocess.run(cmd,env={**os.environ,**env},cwd=cwd,check=True,
                               stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
                changed = inventory(tree,control/"src")
                assert changed.get(entry) != expected[entry], (entry,kind)
                refused.append(entry)
                print(kind,entry,flush=True)
            except subprocess.CalledProcessError as e:
                print(e.stderr.decode()[-2500:],flush=True)
                raise RuntimeError(entry) from None
            finally:
                target.write_text(source)
    section.update(entries=len(actual),skips_refused=len(section["skip"]),
                   substitutions_refused=len(section["discard"]))
