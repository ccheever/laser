"""Recheck dependency availability before trying the minimal callers.

Arguments represent table IDs. The upstream interfaces reserve names.
When one lands, inspect its ABI before relying on this diagnostic.
"""
from pathlib import Path
import os
import re
import subprocess

here = Path(__file__).resolve().parent
kernel = here.parents[3] / "kernel/style"
cli = here.parents[1]
for provider, prefix in [(kernel, "ks_"), (cli, "cli_")]:
    interface = (provider / "README.md").read_text()
    names = set()
    for source in provider.rglob("*.lsrk"):
        names.update(re.findall(r"^\s*(?:pub\s+)?fn\s+(\w+)", source.read_text(), re.M))
    for path in sorted(here.glob("*.lsrk")):
        name = re.search(r"return (\w+)\(", path.read_text())[1]
        if not name.startswith(prefix):
            continue
        if name not in interface or name in names:
            raise SystemExit(f"Revisit {path.name} for the current interface of {name}")
        result = subprocess.run([os.environ["LASER"], "check", path.name], cwd=here,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        print(result.stdout, end="")
        assert result.returncode and name in result.stdout
