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


# Every K entry the adapter calls (commands, the pattern predicates, the
# citation scan), and the entries each unmodified suite must reach. A suite
# that stops reaching one (Rust doing that work instead) fails the check, as
# does one that reaches an entry not listed here.
ENTRIES = {str(n) for n in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20, 21, 22,
                            100, 101, 102, 103, 104, 105, 106]} | {"matches0", "matches1", "matches2", "matches3", "is_number", "scan"}
REACHED = {"exact-governs": {"1", "3", "5", "7", "9", "10", "12", "13", "14", "15", "17", "18", "21", "100", "102",
                             "105", "scan", "matches1", "matches2", "matches3"},
           "exact-cli": {"1", "2", "19", "20", "103"}}


def tests(repo, package, env):
    """0 when the suite passes, 1 when a test fails; a build failure or any
    other exit raises, so it can never count as a refusal."""
    cmd = ["cargo", "test", "--offline", "--locked", "-q", "-p", package, "--"]
    for name in STOCK[package]:
        cmd += ["--skip", name]
    built = subprocess.run(cmd[:7] + ["--no-run"], cwd=repo, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    assert built.returncode == 0, f"R9: {package} does not build"
    run = subprocess.run(cmd, cwd=repo, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if run.returncode == 0:
        return 0
    assert run.returncode == 101 and "test result: FAILED" in run.stdout, f"R9: {package} exit {run.returncode}\n{run.stdout[-2000:]}"
    return 1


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
    union = set(reached["exact-governs"]) | set(reached["exact-cli"])
    expected = {package: sorted(names, key=lambda x: (len(x), x)) for package, names in REACHED.items()}
    same = all(set(reached[p]) == REACHED[p] for p in STOCK) and union <= ENTRIES
    evidence["r9"] = dict(reached=reached, expected=expected, same_as_expected=same, entries=len(union),
                          unreached=sorted(ENTRIES - union, key=lambda x: (len(x), x)), refused_by=result)
    # Leave the ordinary adapter in place.
    subprocess.run([sys.executable, "oracle/adapter/build.py"], check=True)
    return same and len(result) == len(union) and all(v is not None for v in result.values())
