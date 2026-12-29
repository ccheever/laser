"""Start something that may never end, and leave nothing of it behind.

A test that finds a mistake in a list of blocks can go round in it for ever. `subprocess.run(…, timeout=…)` ends only what it has started itself, and
what that has started goes on: three times a `node` ran for more than an hour here."""
import os
import resource
import signal
import subprocess as sp
import sys


def run(command, seconds, **how):
    """As `subprocess.run` with the text of what it says. After so many seconds, or if somebody ends this one, all that it has started ends too."""
    def alone():
        os.setsid()
        resource.setrlimit(resource.RLIMIT_CPU, (int(3 * seconds), resource.getrlimit(resource.RLIMIT_CPU)[1]))      # should nobody be left to end it
    before = signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))      # so that `finally` gets its turn
    p = sp.Popen([*map(str, command)], stdout=sp.PIPE, stderr=sp.PIPE, text=True, preexec_fn=alone, **how)
    try:
        out, err = p.communicate(timeout=seconds)
        return sp.CompletedProcess(command, p.returncode, out, err)
    finally:
        end(p)
        signal.signal(signal.SIGTERM, before)


def end(p):
    """Ask first, because those in there may have started others in the same way."""
    for how, wait in (signal.SIGTERM, 5), (signal.SIGKILL, 5):
        try:
            os.killpg(p.pid, how)
            p.wait(wait)
        except (ProcessLookupError, PermissionError):       # nobody is left
            break
        except sp.TimeoutExpired:
            continue
