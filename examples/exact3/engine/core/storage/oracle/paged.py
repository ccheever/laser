"""Exercise physical page retention with the native generated owner binding."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess


def check_paged(src, group):
    # The paged emitter checks every function, including unrelated ones.
    # Project only the original declarations used by the word pool.
    types = (src / "types.lsrk").read_text()
    declarations = re.findall(
        r"^const CORE_(?:NO_SLOT|SLOT_LIMIT):[^\n]+|^record CoreColumnRead:\n(?:\t[^\n]+\n)+",
        types, re.M,
    )
    assert len(declarations) == 3
    source = "\n".join(declarations + [
        (group / "shared.lsrk").read_text(),
        (group / "word_pool.lsrk").read_text(),
    ])
    Path("word.lsrk").write_text(source)
    laser = os.environ["LASER"]
    verify = ["verify", "word.lsrk", "--target=native64", "--lean", "--json"]
    build = ["build", "word.lsrk", "--owner", "CoreWordPool", "--paged",
             "--release", "--lean", "--emit-abi", "native", "--static-lib", "libword.a"]
    report = json.loads(subprocess.check_output([laser, *verify]))
    assert report["ok"] and report["lean_certify_ok"]
    subprocess.run([laser, *build], check=True)
    Path("paged.rs").write_text((group / "oracle/paged.rs").read_text())
    driver = ["--edition", "2021", "-C", "opt-level=3", "-C", "panic=abort",
              "-L", "native=.", "-l", "static=word", "paged.rs", "-o", "inspect"]
    rustc = os.environ.get("RUSTC") or subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
    subprocess.run([rustc, *driver], check=True)
    output = subprocess.check_output(["./inspect"], text=True)
    print(output, end="")
    return {
        "source_sha256": hashlib.sha256(source.encode()).hexdigest(),
        "verify": "$LASER " + " ".join(verify),
        "build": "$LASER " + " ".join(build),
        "probe": "$RUSTC " + " ".join(driver) + " && ./inspect",
        "input": "retention.bin",
        "observations": output.splitlines(),
        "lean": {k: report[k] for k in ("lean_total_sites", "lean_approved_sites")},
    }
