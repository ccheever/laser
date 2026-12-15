"""Exercise each early-return fault in the same test executable as the real probes."""
import json, os, subprocess
from pathlib import Path

def require_calls(expected, actual):
    if not expected or expected != actual:
        raise ValueError(sorted(expected ^ actual))

def calls(directory):
    return {p.name for p in Path(directory).iterdir()}

if __name__ == "__main__":
    rows = [json.loads(s) for s in Path("probe-artifacts.jsonl").read_text().splitlines()]
    [exe] = [r["executable"] for r in rows if r["reason"]=="compiler-artifact" and
             r["target"]["name"]=="contract_syntax" and r["executable"] and r["profile"]["test"]]
    expected = set(Path("exports").read_text().split())
    require_calls(expected, calls("probe.calls"))
    with Path("skips").open("w") as log:
        for name in sorted(expected):
            directory = Path("faults", name).resolve()
            directory.mkdir(parents=True)
            env = dict(os.environ, TREE_SKIP=name, TREE_TRACE=str(directory))
            with (directory.parent/(name+".log")).open("w") as out:
                result = subprocess.run([exe, "ast::tree_probe"], env=env, cwd="work/contract/syntax",
                                        stdout=out, stderr=subprocess.STDOUT, timeout=30)
            actual = calls(directory)
            assert "skipped" in actual and name not in actual, (name,actual)
            try:
                require_calls(expected, actual-{"skipped"})
            except ValueError:
                print(name, "assertion" if result.returncode else "trace", file=log)
            else:
                raise AssertionError(name)
    print("Rejected early returns:",len(expected))
