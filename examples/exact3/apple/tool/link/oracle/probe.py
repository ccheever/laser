"""Deliberately change just the runtime library below the actual Rust adapter."""
from collections import Counter
from pathlib import Path
import json
import os
import shutil

import integrate

def probe(work, body, run, collect, identity):
    expected = json.loads(Path("oracle/vectors.json").read_text())
    # The eight disjoint case families have one recognizable output each.
    # Keep signatures, generated Rust, inputs and compile-time constants fixed.
    tokens = ["-file-prefix-map", "-oso_prefix", "release/libexact_apple_",
              "FoldHinge.swift", "ForegroundBlur.swift", "TextBox.swift",
              "switchViewType", "list.example/"]
    altered = body
    for token in tokens:
        assert token in body
        altered = altered.replace(token, "Z" + token[1:])
    folder = work / "changed"
    folder.mkdir(exist_ok=True)
    (folder / "link.lsrk").write_text(altered)
    run(os.environ["LASER"], "build", "link.lsrk", "--release", "--lean",
        "--static-lib", "liblink.a", cwd=folder)
    try:
        integrate.install()
        collect(True)
        for name in ["facts.rs", "verify.rs", "literals.rs"]:
            shutil.copyfile(work / name, folder / name)
        (folder / "abi").mkdir(exist_ok=True)
        shutil.copyfile(work / "abi/link.rs", folder / "abi/link.rs")
        observed = collect(True, changed=folder)
    finally:
        integrate.restore()
    assert len(expected) == len(observed)
    changed = Counter()
    for before, after in zip(expected, observed):
        assert after[:-1] == before[:-1]
        value = before[-1]
        if isinstance(value, str):
            for token in tokens:
                value = value.replace(token, "Z" + token[1:])
        assert after[-1] == value, (before[0], "unexpected adapter response")
        if after != before:
            changed[before[0]] += 1
    assert len(changed) == len(tokens), changed
    result = identity(body)
    result.update(control_cases=len(expected), changed=dict(changed), markers=tokens)
    Path("probe.json").write_text(json.dumps(result, indent=2)+"\n")
    print(changed)
