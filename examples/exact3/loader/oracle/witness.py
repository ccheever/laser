"""Reproduce the four fresh audit mutations missed by the old K-only replay."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

faults = {
    "M4": ("core", "if closed: return loader_copy", "if false: return loader_copy"),
    "M6": ("faults", "for j in p..<end:", "for j in p+1..<end:"),
    "M8": ("cache", "loader_add(a: d[1], b: d[2])", "d[1]+d[2]"),
    "M10": ("exls", "if size>65536: return 2", "if size>65537: return 2"),
}

def witnesses():
    rejected = {}
    for key, (name, old, new) in faults.items():
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)/"copy"
            shutil.copytree(".", path)
            file = path/f"{name}.lsrk"
            source = file.read_text()
            assert source.count(old) == 1, (name, old)
            file.write_text(source.replace(old, new))
            trial = subprocess.run([sys.executable, "oracle/mutate.py", name], cwd=path,
                                   stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            assert trial.returncode and "Error: laser_test_loader_" in trial.stdout, (key, trial.stdout[-800:])
            case = trial.stdout.split("Error: laser_test_loader_")[-1].splitlines()[0]
            print(key, name, "refused by", case, flush=True)
            rejected[key] = [name, old, new, case]
    return rejected

if __name__ == "__main__":
    witnesses()
