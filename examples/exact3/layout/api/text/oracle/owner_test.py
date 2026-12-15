import os
import resource
import subprocess
import tempfile
from pathlib import Path
import owner


def tests():
    # A mutation can delete the push from a grow-until-full loop.
    resource.setrlimit(resource.RLIMIT_CPU, (30, 30))
    with tempfile.TemporaryDirectory() as work:
        path = Path(work, "owned.lsrk")
        path.write_text(owner.source() + Path("oracle/owner_tests.lsrk").read_text())
        subprocess.run([os.environ["LASER"], "test", path], check=True)


if __name__ == "__main__":
    tests()
