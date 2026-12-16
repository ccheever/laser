"""A correct answer from a substituted Rust body must still fail the test."""
import re
import shutil

from group_runner import evidence, oracle, run, rustc, work

# One binding unique to each successful public invocation in runtime.rs.
entries = {
    "literals": ("cli_literals", """crate::reference::literals(text, typescript).map(|v|
        v.into_iter().map(|l| Lit { text:l.text, joined:l.joined, grant:l.grant }).collect())"""),
    "keys": ("cli_grant_keys", """crate::reference::keys(&lits.iter().map(|l| crate::reference::Lit {
        text:l.text.clone(), joined:l.joined, grant:l.grant }).collect::<Vec<_>>(), line)"""),
    "decode_grant": ("cli_decode_grant", "crate::reference::decode_grant(text, typescript)"),
    "kept_names": ("cli_kept_names", "crate::original::kept_names(root)"),
    "source_use": ("cli_source_use", "crate::original::source_use(file, name, commands)"),
    "check": ("cli_grant_publish", "crate::original::check(file, root, strings)"),
}


def check(libs, deps):
    folder = work / "controls"
    for sub in ("abi", "original", "ported"):
        (folder / sub).mkdir(exist_ok=True, parents=True)
    for name in ("original/literals.rs", "reference.rs", "app_link.rs", "inputs.rs"):
        shutil.copy(work/name, folder/name)
    # No vector-only helpers in the reference or the overlay.
    (folder/"original.rs").write_text((work/"original.rs").read_text().split("pub(super) fn uses(")[0])
    path = oracle / "adapter"
    for source, dest in (("literals.rs", "reader.rs"), ("grants.rs", "ported.rs")):
        code = (path/source).read_text()
        names = re.findall(r"(?m)^pub(?:\(\w+\))? fn (\w+)\(", code)
        assert sorted(names) == sorted(list(entries)[:3] if source=="literals.rs" else list(entries)[3:])
        for name in names:
            signature = re.search(rf"(?m)^pub(?:\(\w+\))? fn {name}\(([^)]*)\) -> [^{{]+{{", code)
            args = ", ".join(re.findall(r"(\w+): ", signature[1]))
            answer = entries[name][1]
            wrapper = f"""{signature[0]}
    if crate::substitute("{name}", "rust") {{ return {answer}; }}
    let actual = probe_body_{name}({args});
    if crate::substitute("{name}", "after") {{ return {answer}; }}
    actual
}}
"""
            body = signature[0].replace("fn "+name+"(", "fn probe_body_"+name+"(")
            code = code[:signature.start()] + wrapper + body + code[signature.end():]
        (folder/dest).write_text("use crate::cli_k;\n" + code)
    (folder/"ported/literals.rs").write_text("use crate::cli_k;\n" + (path/"literals.rs").read_text())
    # Instrument only successful returns of the generated FFI calls, in scratch.
    found = set()
    for abi in (work/"abi").glob("*.rs"):
        code = abi.read_text()
        for name, (entry, _) in entries.items():
            if "pub fn "+entry+"(" not in code:
                continue
            pos = code.index("LaserError::from_status(st)?;", code.index("pub fn "+entry+"("))
            pos = code.index("\n", pos)
            hook = f'\n    if crate::observed("{name}") {{ assert!(out_ret > 0); out_ret = 0; }}'
            code = code[:pos] + hook + code[pos:]
            found.add(name)
        (folder/"abi"/abi.name).write_text(code)
    assert found == set(entries)
    shutil.copy(oracle/"runtime.rs", folder/"driver.rs")
    rustc("controls/driver", "runtime_probe", "-Lnative=.", *libs, deps=deps)
    counts = {"entries": len(entries), "skipped": 0, "discarded": 0}
    for name in entries:
        for mode, status, message in (("native", 0, "used"), ("rust", 7, "missing"), ("after", 7, "discarded")):
            output = run(2, mode+"_"+name, ["./runtime_probe", name, mode], exits=(status,))
            assert output.strip() == message+" "+name
            evidence["rungs"]["2"][-1].update(equal=True, called=mode!="rust",
                                             consumed=mode=="native", refused=status==7)
            if status:
                counts["skipped" if mode=="rust" else "discarded"] += 1
    evidence["runtime_controls"] = list(entries)
    evidence["runtime_counts"] = counts
