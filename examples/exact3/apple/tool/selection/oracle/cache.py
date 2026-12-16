"""Check the frozen mutation inputs before accepting a previous sweep."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess

from receipt import digest


def key(program, identity):
    import matrix
    import replay
    # The second unit consumes results of the original library. None of
    # its declarations are called by that library's mutation checker.
    ordered = Path("order").read_text().splitlines()
    extra = "handoff.lsrk"
    if extra in ordered:
        if ordered.pop() != extra:
            raise ValueError("handoff must follow the original providers")
        suffix = "\n" + Path(extra).read_text()
        if not program.endswith(suffix):
            raise ValueError("unexpected handoff projection")
        program = program[:-len(suffix)]
    paths = [Path(p) for p in ordered] + [Path("../types.lsrk"), Path("../oracle/projections.py"),
            Path("../oracle/native_report.py"), Path("mutation-survivors.tsv")]
    paths += [Path("oracle")/p for p in ("vectors.jsonl","matrix.py","survey.py",
              "replay.py","partition.py","query_seeds.py","drawing_audit.py")]
    paths += sorted(Path("oracle").glob("*_tests.py"))
    inputs = {str(p):digest(p) for p in paths}
    # The old audit consults only its own rows in the equivalence ledger.
    ledger = "mutation-survivors.tsv"
    inputs[ledger] = sha256(b"".join(line for line in Path(ledger).read_bytes().splitlines(True)
                              if not line.startswith(b"selection/handoff.lsrk\t"))).hexdigest()
    return dict(identity, inputs=inputs,
                order=sha256(("\n".join(ordered)+"\n").encode()).hexdigest(),
                joined=sha256(program.encode()).hexdigest(),
                vectors=sha256(replay.tests(replay.rows()).encode()).hexdigest(),
                checker=sha256(matrix.checker().encode()).hexdigest())


def checked(folder, program, identity, previous):
    import matrix
    actual = key(program,identity)
    old = previous["rung2"]
    if actual != old["mutation_inputs"]:
        stale = [p for p, value in actual["inputs"].items()
                 if old["mutation_inputs"]["inputs"].get(p)!=value]
        raise ValueError(f"stale mutation inputs {stale}, refresh affected sweeps")
    # Always link and execute the comparison with this run's archive.
    matrix.compile_checker()
    subprocess.run(["cc", "expected.o", "libselection.a", "-lm", "-o", "control"],
                   cwd=folder, check=True)
    subprocess.run(["./control"], cwd=folder, check=True)
    print("Verified unchanged mutation inputs", len(actual["inputs"]),
          identity["compiler_pin"], flush=True)
    return actual, old["query_seeds"], old["loans"]["drawing_audit"], old["survey"]["results"]
