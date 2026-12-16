"""Check the exact inputs of offline sweeps. Never reuse results across pins."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

host = Path(__file__).resolve().parents[1]
pin = os.environ.get("K_PIN") or os.environ.get("LASER_PIN")
if not pin and Path("start-pin").is_file():
    pin = Path("start-pin").read_text().strip()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inputs():
    files = sorted(p for glob in ("*.lsrk", "tests/*.lsrk", "vendor/**/*",
                   "oracle/ledger.lsrk", "oracle/replay.lsrk", "oracle/player.lsrk",
                   "oracle/sweep.sh", "oracle/vectors.gz")
                   for p in host.glob(glob) if p.is_file())
    return {str(p.relative_to(host)): digest(p.read_bytes()) for p in files}


def verify():
    manifest = json.loads((host/"mutation-inputs.json").read_text())
    rows = list(csv.DictReader((host/"mutation-survey.tsv").open(), delimiter="\t"))
    files = inputs()
    assert sorted(row["file"] for row in rows) == sorted(p.name for p in host.glob("*.lsrk"))
    for row in rows:
        name = row["file"]
        run = manifest[row["inputs"]]
        assert row["compiler_pin"] == run["pin"]
        assert files[name] == run["files"][name], ("resweep", name)
        assert int(row["sampled"]) == sum(int(row[k]) for k in ("refused", "equivalent", "timeouts"))
        if "revision" in run:
            continue  # Archived only. No credit on the current pin.
        assert files == run["files"], ("sweep inputs changed", name)
        if pin == run["pin"]:
            print("Verified sweep inputs", name, pin)
        else:
            print("Historical sweep only", name, run["pin"])


def seeds():
    files = inputs()
    for name in ("oracle/mutate.py", "oracle/embedded.lsrk", "oracle/proofs.py", "check.sh"):
        files[name] = digest((host/name).read_bytes())
    key = digest(json.dumps([pin, files], sort_keys=True).encode())
    saved = host/"oracle/seed-results.json"
    previous = json.loads(saved.read_text()) if saved.exists() else {}
    if pin and previous.get("key") == key and not os.getenv("GH_REFRESH_FAULTS"):
        print("Verified cached K faults", key)
        results = previous["results"]
    else:
        print("Running K faults", key)
        results = subprocess.check_output([sys.executable, "-u", host/"oracle/mutate.py"],
                                          text=True).splitlines()
        Path("seed-results.json").write_text(json.dumps(
            dict(pin=pin, key=key, results=results), indent=2) + "\n")
    assert results and all(line.startswith("refused ") for line in results)
    Path("mutations").write_text("\n".join(results) + "\n")
    Path("seed-key").write_text(key)
    print("K faults refused", len(results))


if __name__ == "__main__":
    {"verify": verify, "seeds": seeds}[sys.argv[1]]()
