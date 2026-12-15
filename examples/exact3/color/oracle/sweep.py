"""Fast checked replay for kmutate. Run from the copied crate root."""
import os
import guards
import platform
import sys
from pathlib import Path
import re
import subprocess
import tempfile

def test(replace=None, x86=False):
    with tempfile.TemporaryDirectory() as tmp:
        d = Path(tmp)
        parts = Path("join").read_text().splitlines()
        inputs = ["oracle/probe.lsrk", "oracle/primaries.lsrk", "oracle/replay.lsrk",
                  "tests.lsrk", "oracle/cases.lsrk"]
        if x86:
            parts[parts.index("platform.lsrk")] = "platform_x86_64.lsrk"
            inputs[-1] = "oracle/cases_x86_64.lsrk"
        source = d/"replay.lsrk"
        library = "".join(Path(p).read_text() for p in parts)
        if replace:
            library = replace(library)
        source.write_text(library + guards.predicates(library) + "".join(Path(p).read_text() for p in inputs))
        log = subprocess.check_output([os.environ["LASER"], "build", source, "--dev",
                                      "--force-all-checks", "--lean", "--emit-abi", d], text=True)
        obj = re.search(r"^\s*obj: (.*)$", log, re.M)[1]
        names = re.findall(r"uint32_t (laser_test_color_\w+)\(", (d/"replay.h").read_text())
        assert len(names) == source.read_text().count("fn test_color_") > 120
        calls = [f'if ({n}(&ok) || !ok) {{ puts("{n}"); return 1; }}' for n in names]
        (d/"main.c").write_text('#include <stdio.h>\n#include "replay.h"\nint main(void) { bool ok;\n'
                               + '\n'.join(calls) + '\nreturn 0; }\n')
        subprocess.run(["clang", d/"main.c", obj, "-lm", "-o", d/"check"], check=True)
        subprocess.run([d/"check"], check=True, timeout=10)

if __name__ == "__main__":
    test(x86="--x86" in sys.argv or platform.machine().lower() in ("x86_64", "amd64"))
