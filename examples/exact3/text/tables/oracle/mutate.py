"""Change K only in scratch. Require a test failure, never a build failure."""
import json
import os
from pathlib import Path
import subprocess

scratch = Path(os.environ["TMPDIR"])
source = (scratch / "tests.lsrk").read_text()
cases = [
    ("line", "TT_LINE_BREAK_VALUES[tag]", "TT_LINE_BREAK_VALUES[0]"),
    ("run", "runs>>16", "runs>>17"),
    ("version", "TT_UNICODE_VERSION[i]", "TT_UNICODE_VERSION[0]"),
    ("width", "TT_WIDTH_VALUES[tag]", "TT_WIDTH_VALUES[0]"),
]
for name, old, new in cases:
    assert source.count(old) == 1, old
    path = scratch / f"mutant_{name}.lsrk"
    path.write_text(source.replace(old, new))
    result = subprocess.run([os.environ["LASER"], "test", path, "--target=native64", "--json"],
                            text=True, stdout=subprocess.PIPE)
    print(name, result.stdout.strip())
    assert result.returncode and json.loads(result.stdout)["failed"] > 0
