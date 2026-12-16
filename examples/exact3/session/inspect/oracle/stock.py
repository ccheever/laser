"""Run the full control with identical temp roots and no K linkage."""
import json
import os
from pathlib import Path
import shlex
import subprocess
from adapter.install import fixtures
from results import summarize


def main():
    env = os.environ.copy()
    base = Path(env["CARGO_TARGET_DIR"]).resolve()
    tree = Path(env["RUST_TREE"]).resolve()
    dest = base/"inspect_stock"
    overlay = dest/"overlay"
    dest.mkdir(exist_ok=True)
    temp = Path(env.get("TMPDIR", dest/"tmp")).resolve()
    temp.mkdir(exist_ok=True, parents=True)
    env["TMPDIR"] = os.environ["TMPDIR"] = str(temp)
    fixtures(tree, overlay)
    build = ["cargo","build","--offline","--locked","-p","exact-cli","--bins"]
    subprocess.run(build, cwd=tree, env=env, check=True)
    symbols = subprocess.check_output(["nm",base/"debug/exact"], text=True)
    assert "laser_ses_lookup" not in symbols
    env.update(RUSTC_WRAPPER=str(Path("oracle/adapter/rustc.py").resolve()),
               INSPECT_OVERLAY=str(overlay), EXACT_SESSION_TEST_PREBUILT="1",
               SES_INSPECT_CONTROL="1")
    env.pop("RUST_TEST_THREADS", None)
    cmd = ["cargo","test","--offline","--locked","--config",
           "profile.dev.package.exact-session.codegen-units=196","--no-fail-fast",
           "-p","exact-session","--","--test-threads=1"]
    p = subprocess.run(cmd, capture_output=True, cwd=tree, text=True, env=env)
    log = p.stdout+"\n"+p.stderr
    (dest/"stock.log").write_text(log)
    row = {"command":shlex.join(cmd), "exit":p.returncode}
    summarize(log, row, False, dest, tree, temp)
    Path("stock.json").write_text(json.dumps(row, indent=2)+"\n")
    print(row["passed"], row["failed"], row["ignored"], row["failures"])
    return p.returncode


if __name__ == "__main__":
    raise SystemExit(main())
