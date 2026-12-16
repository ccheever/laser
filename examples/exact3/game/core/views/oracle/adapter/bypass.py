from pathlib import Path
import subprocess
import sys
probe = sys.argv[1]
baseline = subprocess.run([probe, "0"], timeout=60, capture_output=True, text=True)
if baseline.returncode:
    raise RuntimeError(("baseline", baseline.returncode, baseline.stdout, baseline.stderr))
if baseline.stdout != Path("call-sites").read_text():
    raise RuntimeError(("site mismatch", baseline.stdout))
Path("observed-sites").write_text(baseline.stdout)
entries = Path("entry-names").read_text().splitlines()
observed = baseline.stdout.splitlines()
tests = list(enumerate(entries))
# For entries used at several sites, require a behavioral failure even
# when the other calls to the very same binding continue to work.
calls = [row.split()[1] for row in observed]
repeated = [row for row in observed if calls.count(row.split()[1])>1]
tests.extend((len(entries) + i, row) for i, row in enumerate(repeated))
tests.extend((48+i, "replacement "+name) for i,name in enumerate(
    ("layer_put","layer_finish","snapshot_acquire","snapshot_retire",
     "layer_instance","layer_read","gc_owner_ordered_ordinal","scene_resize","scene_present")))
for i, name in tests:
    proc = subprocess.run([probe, str(1 << i)], timeout=60, capture_output=True, text=True)
    if proc.returncode == 0:
        raise SystemExit("accepted skip "+name)
    if proc.returncode != 42 or "behavior failed" not in proc.stdout.splitlines():
        raise RuntimeError((name, proc.returncode, proc.stdout, proc.stderr))
    print("refused", name)
