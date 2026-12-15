"""Reproduce the independent audit mutations missed by earlier K-only replay."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

faults = {
    "A": ("cache", "if d[1]==0 and not validator:", "if d[1]==0:"),
    "B": ("cache", "loader_add(a: at, b: stale)", "at+stale"),
    "F": ("headers", "which!=0 and (seen&which)==0", "which!=0"),
    "G": ("headers", "for i in 0..<9:", "for i in 0..<8:"),
    "M4": ("core", "if closed: return loader_copy", "if false: return loader_copy"),
    "M6": ("faults", "for j in p..<end:", "for j in p+1..<end:"),
    "M8": ("cache", "loader_add(a: d[1], b: d[2])", "d[1]+d[2]"),
    "M10": ("exls", "if size>65536: return 2", "if size>65537: return 2"),
}

expected = {
    "A": "zero_age_validator", "B": "stale_deadline",
    "F": "first_validator", "G": "first_validator",
    "M4": "failure_text", "M6": "transfer_mixed_kinds",
    "M8": "swr_addition", "M10": "encoded_size",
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
            assert case == expected[key], (key, case, trial.stdout[-800:])
            print(key, name, "refused by", case, flush=True)
            rejected[key] = [name, old, new, case]
    return rejected

if __name__ == "__main__":
    witnesses()
