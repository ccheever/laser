"""Bound each tool invocation, including native test arms spawned by Laser."""
import os
import signal
import subprocess


def bounded(cmd, timeout, **kwargs):
    with subprocess.Popen(cmd, start_new_session=True, **kwargs) as proc:
        try:
            out, err = proc.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            # The new session isolates this invocation from concurrent checks.
            # Kill only its own PIDs. A stuck arm can outlive the driver.
            try:
                rows = subprocess.check_output(
                    ["ps", "-axo", "pid=,pgid="], text=True, timeout=5)
                for row in rows.splitlines():
                    pid, group = map(int, row.split())
                    if group == proc.pid and pid != proc.pid:
                        try:
                            os.kill(pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
            finally:
                proc.kill()
            raise
        return subprocess.CompletedProcess(cmd, proc.returncode, out, err)
