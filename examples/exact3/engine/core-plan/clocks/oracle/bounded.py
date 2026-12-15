"""Own each subprocess and bound the whole command, including compiler children."""
import os
import signal
import subprocess


def run(cmd, *, timeout=300, **kwargs):
    with subprocess.Popen(cmd, start_new_session=True, **kwargs) as child:
        try:
            stdout, stderr = child.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            # The new process group contains only children of this command.
            os.killpg(child.pid, signal.SIGKILL)
            child.communicate()
            raise
        return subprocess.CompletedProcess(cmd, child.returncode, stdout, stderr)
