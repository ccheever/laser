"""R9: the check fails when K is skipped.

Builds the R9 variant of the adapter, runs the crate's unmodified tests once
to log every K entry they reach (all must pass apart from the stock failures,
which are skipped here and only here), then once per entry with that entry
returning early. Each entry must make a test fail, in exact-governs or, for
an entry only the dependent reaches, in exact-cli.
"""
import os, subprocess, sys
from pathlib import Path

STOCK = {"exact-governs": ["a_check_that_names_nothing_is_refused", "every_header_parses",
                           "every_tracked_path_is_governed"],
         "exact-cli": ["every_cli_id_is_produced_by_its_fixture"]}


def tests(repo, package, env):
    cmd = ["cargo", "test", "--offline", "--locked", "-q", "-p", package, "--"]
    for name in STOCK[package]:
        cmd += ["--skip", name]
    return subprocess.run(cmd, cwd=repo, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode


def r9(s, evidence):
    repo = s / "repo"
    env = dict(os.environ, GV_R9="1", CARGO_PROFILE_DEV_DEBUG="0", RUST_TEST_THREADS="1")
    subprocess.run([sys.executable, "oracle/adapter/build.py"], check=True, env=env)
    log = s / "r9-entries.txt"
    reached = {}
    for package in STOCK:
        log.unlink(missing_ok=True)
        status = tests(repo, package, dict(env, GV_LOG=str(log)))
        assert status == 0, f"R9 baseline: {package} fails with every entry calling K"
        reached[package] = sorted(set(log.read_text().split()), key=lambda x: (len(x), x))
    log.unlink(missing_ok=True)
    result = {}
    for entry in sorted(set(reached["exact-governs"]) | set(reached["exact-cli"]), key=lambda x: (len(x), x)):
        refused_by = None
        for package in STOCK:
            if entry in reached[package] and tests(repo, package, dict(env, GV_SKIP=entry)) != 0:
                refused_by = package
                break
        result[entry] = refused_by
        print("R9", entry, "refused by" if refused_by else "ACCEPTED", refused_by or "", flush=True)
    evidence["commands"].append(dict(
        cmd="GV_R9=1 python3 oracle/adapter/build.py; GV_SKIP=<entry> cargo test -p <package> -- --skip <stock failures>",
        entries=len(result), refused=sum(v is not None for v in result.values())))
    evidence["r9"] = dict(reached=reached, refused_by=result)
    # Leave the ordinary adapter in place.
    subprocess.run([sys.executable, "oracle/adapter/build.py"], check=True)
    return all(v is not None for v in result.values())
