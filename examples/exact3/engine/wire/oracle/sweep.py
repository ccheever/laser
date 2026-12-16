"""Sample only explicitly selected files. Verify the input hashes on later checks."""
import csv, hashlib, json, os, shlex, subprocess, sys, tempfile
from pathlib import Path

driver = Path(__file__).resolve().parent
root = Path.cwd()
cache = Path("oracle/km-cache.json")
pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]

def manifest(name):
    generator = {"generate", "table", "project", "rust", "debug", "debug_data"}
    return Path("oracle/generator" if root.name == "wire" and Path(name).stem in generator else "oracle/sources")

def digest(name):
    listing = manifest(name)
    paths = {listing, Path(name), *map(Path, listing.read_text().split()), *Path("vendor").rglob("*.lsrk")}
    hashes = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}
    for script in ("quick.py", "join.py", "sweep.py"):
        hashes["driver/" + script] = hashlib.sha256((driver / script).read_bytes()).hexdigest()
    hashes["compiler"] = pin
    return hashlib.sha256(json.dumps(hashes, sort_keys=True).encode()).hexdigest()

def full(name):
    from join import joined
    with tempfile.TemporaryDirectory() as tmp:
        f = Path(tmp) / "suite.lsrk"
        f.write_text(joined(manifest(name)))
        result = subprocess.run([os.environ['LASER'], 'test', f.name, '--target=native64', '--json'],
                                cwd=tmp, env=dict(os.environ, CCC_OVERRIDE_OPTIONS="x-fuse-ld=lld"),
                                check=True, capture_output=True, text=True)
        data = json.loads(result.stdout)
        entry, = data['entries']
        assert data['ok'] and data['passed'] and entry['status'] == 'complete' and entry['path'] == f.name

def main():
    entries = json.loads(cache.read_text()) if cache.exists() else {}
    summary = Path("oracle/km-summary.tsv")
    rows = {r['file']:r for r in csv.DictReader(summary.open(), delimiter='\t')}
    if sys.argv[1:] == ['--verify']:
        for name, record in entries.items():
            assert record['sha256'] == digest(name) and rows[name] == record['result'], name
            print('Verified sweep inputs', name, record['sha256'])
        return
    if sys.argv[1:2] == ['--full']:
        full(sys.argv[2])
        return
    if len(sys.argv) < 2:
        sys.exit('Specify the changed implementation filenames or --verify')
    work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "exact3-check/sweeps" / root.name
    work.mkdir(parents=True, exist_ok=True)
    for name in sys.argv[1:]:
        assert Path(name).parent == Path('.') and name.endswith(".lsrk") and Path(name).is_file()
        sha = digest(name)
        if entries.get(name, {}).get("sha256") == sha:
            continue
        output = work / (Path(name).stem + ".tsv")
        fast = shlex.join([sys.executable, str(driver / "quick.py"), str(manifest(name))])
        run = shlex.join([sys.executable, str(driver / "sweep.py"), '--full', name])
        result = subprocess.run(["kmutate",name,"--root",str(root),"--fast",fast,"--run",run,
                                 "--jobs","2","--max","40","--seed","1","--timeout","300",
                                 "--out",str(output)])
        if result.returncode not in (0,1):
            sys.exit(result.returncode)
        faults = list(csv.DictReader(output.open(), delimiter='\t', quoting=csv.QUOTE_NONE))
        assert faults and all(f['result'] in ('refused','SURVIVED') for f in faults)
        caught = sum(f['result']=='refused' for f in faults)
        assert digest(name) == sha
        rows[name] = dict(file=name, seeded=str(len(faults)), refused=str(caught),
                          survived=str(len(faults)-caught), compiler_pin=pin)
        entries[name] = dict(sha256=sha, result=rows[name])
        cache.write_text(json.dumps(entries, indent=2, sort_keys=True)+'\n')
        with summary.open('w') as f:
            w = csv.DictWriter(f, list(rows[name]), delimiter='\t', lineterminator='\n')
            w.writeheader()
            w.writerows(rows[k] for k in sorted(rows))

if __name__ == "__main__":
    main()
