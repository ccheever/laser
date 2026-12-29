"""How long a proof may take: time of the processor. By the clock on the wall, a busy machine proves less and ships slower loops. LLP 0068.013."""
import math
import os
import signal
import subprocess as sp
import tempfile
import time

WALL = 10                                                   # by the clock on the wall it may take so many times as long, and then it is given up all the same


def limited(cmd, seconds):
    """The same command, but the system ends it once it has worked for so many seconds."""
    return ["/bin/sh", "-c", 'ulimit -S -t "$0" && exec "$@"', str(math.ceil(seconds)), *map(str, cmd)]


def late(code):
    return code == -signal.SIGXCPU


def worked(cmd, seconds):
    """Run it, and tell for how many seconds it has worked."""
    with tempfile.TemporaryFile("w+") as out, tempfile.TemporaryFile("w+") as err:
        job, end, nap = sp.Popen(limited(cmd, seconds), stdout=out, stderr=err), time.monotonic() + WALL * seconds, 0.0005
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
