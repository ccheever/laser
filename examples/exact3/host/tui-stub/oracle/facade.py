"""Use rustc to evaluate the actual cfg expressions for every feature vector."""
import json
import os
from pathlib import Path
import re
import subprocess
import audit


def declarations(src):
    # Rustc evaluates the cfg predicates. Replace each declaration with
    # a print of the declared name. A synthetic unix cfg lets us test both
    # target values with the pinned host compiler.
    out = ["fn main() {"]
    for statement in re.sub(r"(?m)^//.*", "", src).strip().split(";"):
        s = statement.strip()
        if not s:
            continue
        if s.startswith("#[cfg("):
            attr, s = s.split("\n", 1)
            out.append(attr.replace("unix", "tui_unix"))
        if s.startswith("pub use "):
            module, names = s[8:].split("::", 1)
            rows = ["=" + module + "/" + name.strip() for name in names.strip("{}").split(",") if name.strip()]
        else:
            assert re.fullmatch(r"(pub )?mod \w+", s), s
            rows = [("+" if s.startswith("pub ") else "-") + s.split()[-1]]
        out.append('{ print!(' + json.dumps("".join(row + "\n" for row in rows)) + '); }')
    return "\n".join(out + ["}"])


def harvest(tmp, src):
    source = tmp / "interface.rs"
    source.write_text(declarations(src))
    exe = tmp / "interface"
    cases = []
    for mask in range(8):
        cfg = [flag for i, key in enumerate(("tui_unix", 'feature="dev-reload"', 'feature="builder"'))
               if mask & (1 << i) for flag in ("--cfg", key)]
        subprocess.run(["rustc", "--edition=2024", source, "-o", exe, *cfg], check=True)
        cases.append(subprocess.check_output([exe], text=True))
    return cases


def vectors(cases):
    return "".join(f'\npub fn test_tui_facade_{i}() -> bool:\n\tfacets fuel\n'
                   f'\treturn tui_face_case(flags: {i},expected: b{json.dumps(s)})\n'
                   for i, s in enumerate(cases))


def install(tmp, lib):
    cases = harvest(tmp, lib.read_text())
    assert vectors(cases) == Path("oracle/facade_vectors.lsrk").read_text()
    exe = tmp / "facade"
    env = dict(os.environ, TUI_ABI=str(tmp / "joined.rs"))
    subprocess.run(["rustc", "--edition=2024", "oracle/adapter/facade.rs", "-L", tmp,
                    "-lstatic=joined", "-o", exe], env=env, check=True)
    expected = "".join(f"{i} {json.dumps(value)}\n" for i, value in enumerate(cases))
    audit.start(tmp)
    p = subprocess.run([exe], check=True, capture_output=True, text=True)
    assert p.stderr == expected and audit.observe(tmp) == {"tui_facade"}
    lib.write_text(p.stdout)
    controls = []
    for mode, marker in (("TUI_BYPASS","bypassed"), ("TUI_SUBSTITUTE","substituted")):
        audit.start(tmp)
        trial = subprocess.run([exe], env=dict(os.environ, **{mode:"tui_facade"}), capture_output=True, text=True)
        assert (tmp/"calls"/marker).read_text() == "tui_facade"
        assert ("tui_facade" in audit.observe(tmp)) == (mode == "TUI_SUBSTITUTE")
        assert trial.returncode or (trial.stderr != expected and trial.stdout != p.stdout)
        controls.append(dict(command=f"{mode}=tui_facade $TMPDIR/facade", exit=trial.returncode))
    audit.start(tmp)
    return dict(feature_sets=len(cases), declarations=[len(s.splitlines()) for s in cases],
                calls=["tui_facade"], controls=controls)
