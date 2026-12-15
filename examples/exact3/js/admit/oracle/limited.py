"""Bound a stage including its children. Timeouts always fail the gate."""
import os
import signal
import subprocess
import sys


def limited(argv, cwd=None, seconds=900):
    with subprocess.Popen(argv, cwd=cwd, text=True, start_new_session=True,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as process:
        try:
            output, _ = process.communicate(timeout=seconds)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            output, _ = process.communicate()
            print(output, flush=True)
            raise
        print(output, flush=True)
        if process.returncode:
            raise subprocess.CalledProcessError(process.returncode, argv)
        return output


if __name__ == '__main__':
    limited(sys.argv[1:])
