"""Stop at the first failing fixed vector. A tool error is never a refusal."""
from pathlib import Path
import hashlib, json, os, re, subprocess, sys, tempfile


def digest(data):
    return hashlib.sha256(data).hexdigest()


def manifest(version, suite):
    inputs = {str(p): digest(p.read_bytes()) for pattern in (
        "*.lsrk", "vendor/**/*", "oracle/*.lsrk", "oracle/vectors.txt",
        "oracle/mutations.tsv", "oracle/fast.py", "oracle/run.py")
        for p in sorted(Path(".").glob(pattern)) if p.is_file()}
    return {"compiler": version, "inputs": inputs, "suite": digest(suite.read_bytes())}


def verify_samples():
    # These original kmutate reports are historical, not a cache for changed joins.
    records = json.loads(Path("oracle/sweep-inputs.json").read_text())
    files = set()
    for key, row in records.items():
        pin = key.split("/")[0]
        raw = json.dumps([pin, row["inputs"]], sort_keys=True, separators=(",", ":"))
        assert row["replay_sha256"] == digest(raw.encode())
        for name, expected in row["samples_sha256"].items():
            assert name not in files
            path = Path("oracle/kmutate") / Path(name).with_suffix(".tsv")
            assert digest(path.read_bytes()) == expected, path
            assert digest(Path(name).read_bytes()) == row["inputs"][name], name
            files.add(name)
    assert files == {p.name for p in Path(".").glob("*.lsrk")}
    return len(files)


def program(source, names):
    guard = "\n".join(f"\tif not {name}(): return {i}" for i, name in enumerate(names))
    return source + "\npub fn replay_until_failure() -> u32:\n\tfacets no_gc, fuel\n" + guard + "\n\treturn 4294967295\n"


def names_in(source):
    return re.findall(r"(?m)^pub fn (test_\w+)\(\) -> bool:", source)


def first(run, path, names):
    result = run(os.environ["LASER"], "run", path, "--entry", "replay_until_failure", check=False)
    if result.returncode or not result.stdout.strip().isdecimal():
        return None
    i = int(result.stdout)
    if i == 4294967295:
        return ""
    return names[i] if i < len(names) else None


if __name__ == "__main__":
    from replay import join, cases
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as directory:
        path = Path(directory)/"probe.lsrk"
        source = join()+"\n"+cases()
        names = names_in(source)
        assert len(names) == source.count("pub fn test_") > 0
        path.write_text(program(source, names))
        failure = first(lambda *args, **kw: subprocess.run(args, text=True, capture_output=True, **kw), path, names)
        if failure:
            sys.exit("rejected by "+failure)
        if failure is None:
            # Let kmutate try its slower command.
            print("fast replay unavailable", file=sys.stderr)
