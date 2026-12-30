"""How long a proof may take: time of the processor. By the clock on the wall, a busy machine proves less and ships slower loops. LLP 0068.013. Only `--within` goes by the clock on the wall, for somebody who waits."""
import math
import os
import signal
import subprocess as sp
import tempfile
import time

UNTIL = [None]                                              # --within: when everything is over, by `time.monotonic()`
WALL = 10                                                   # by the clock on the wall it may take so many times as long, and then it is given up all the same


def over():
    return UNTIL[0] is not None and time.monotonic() >= UNTIL[0]


def by_the_wall(seconds):
    """How long to wait for a proof that may work for so many seconds."""
    return WALL * seconds if UNTIL[0] is None else max(0, min(WALL * seconds, UNTIL[0] - time.monotonic()))


def limited(cmd, seconds):
    """The same command, but the system ends it once it has worked for so many seconds."""
    return ["/bin/sh", "-c", 'ulimit -S -t "$0" && exec "$@"', str(math.ceil(seconds)), *map(str, cmd)]


def late(code):
    return code == -signal.SIGXCPU


def worked(cmd, seconds):
    """Run it, and tell for how many seconds it has worked."""
    with tempfile.TemporaryFile("w+") as out, tempfile.TemporaryFile("w+") as err:
        job, end, nap = sp.Popen(limited(cmd, seconds), stdout=out, stderr=err), time.monotonic() + by_the_wall(seconds), 0.0005
        while not (got := os.wait4(job.pid, os.WNOHANG))[0]:
            if time.monotonic() > end:
                job.kill()
                job.wait()
                raise sp.TimeoutExpired(cmd, WALL * seconds)
            time.sleep(nap := min(2 * nap, 0.05))
        job.returncode = os.waitstatus_to_exitcode(got[1])
        if late(job.returncode):
            raise sp.TimeoutExpired(cmd, seconds)
        out.seek(0), err.seek(0)
        return sp.CompletedProcess(cmd, job.returncode, out.read(), err.read()), got[2].ru_utime + got[2].ru_stime
