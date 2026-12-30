"""What the prover has said is kept from run to run, so that after a change only that is asked which the change can have touched. LLP 0068.009.

A question is known by all that goes into it: the C, the headers, the prover and its version, how it is called, and the parts of this compiler that make many questions out of
one. Where its lines stand doesn't count. The answer about a function is kept once nothing in it ran out of time. Until then, what the prover did say on the way is kept, and for how
many seconds it has worked without an answer. The same seconds would bring the same, so only more of them ask again. If it was stopped before, nothing is kept. The files are where `build` has its own, and `tidy` in units.py throws the oldest away."""
import hashlib
import json
import os
import re
import subprocess as sp
import threading
from concurrent.futures import Future
from contextlib import suppress
from pathlib import Path

from clock import by_the_wall, late, limited, over
from disk import cache, keep
from units import headers

HERE = Path(__file__).resolve().parent
CODE = re.compile(r"AT\((\d+)\)")


def stamp(cbmc):
    """Another version of the prover is another prover."""
    s = os.stat(cbmc)
    return f"{Path(cbmc).resolve()} {s.st_mtime_ns} {s.st_size}"


def place(cbmc, *texts, by=()):
    """Where the answer to this is kept. `by` names the parts of the compiler that decide how it is asked."""
    h = hashlib.sha256(stamp(cbmc).encode() + headers())
    for x in [*((HERE / f).read_text() for f in by), *texts]:
        h.update(hashlib.sha256(x.encode()).digest())
    return cache() / f"{h.hexdigest()[:40]}.proof"


def read(path):
    try:
        got = json.loads(path.read_text())
        os.utime(path)                                      # it was of use, so it stays longer
        return got
    except (OSError, ValueError):
        return None


def write(path, what):
    with suppress(FileNotFoundError):                       # two at once had the same question
        keep(path, json.dumps(what, separators=(",", ":")).encode())


class Said:
    """What the prover has said on the way to one answer."""

    def __init__(self, parts=None):
        self.parts, self.late, self.cut, self.lock, self.asking, self.jobs = dict(parts or {}), False, False, threading.Lock(), {}, Jobs()

    def ask(self, text, job, seconds, mark=None):
        """Whoever asks what somebody else is asking right now waits for that. `mark` is what the question is about."""
        key = hashlib.sha256(text.encode()).hexdigest()[:24]
        with self.lock:
            was = self.parts.get(key, 0)
            if isinstance(was, dict):
                return was
            if was >= seconds:                              # that long it has already worked in vain
                self.late = True
                return None
            if over():                                      # and nobody waits any more: see until.py
                self.late = self.cut = True
                return None
            mine, x = key not in self.asking, self.asking.setdefault(key, Future())
        if not mine:
            return x.result()
        got = None
        try:
            got = job()
            with self.lock:
                if isinstance(got, (dict, int, float)):
                    self.parts[key] = got
                if not isinstance(got, dict) and not self.jobs.over and mark not in self.jobs.gone:      # no time or no memory left, and next time there may be more
                    self.late, self.cut = True, self.cut or got is None and over()
            got = None if isinstance(got, (int, float)) else got
        finally:
            x.set_result(got)
        return got

    def drop(self, mark):
        """Nobody has to know this any more."""
        with self.jobs.lock:
            self.jobs.gone.add(mark)
            for x in self.jobs:
                if x.mark == mark:
                    x.kill()

    def stop(self):
        """Nobody waits for the rest any more."""
        with self.jobs.lock:
            self.jobs.over = True
            for x in self.jobs:
                x.kill()


class Jobs(set):
    """The processes that work on one answer."""

    def __init__(self):
        super().__init__()
        self.over, self.gone, self.lock = False, set(), threading.Lock()


def run(cmd, seconds, jobs, mark=None):
    """As in subprocess, but the seconds are those that it works, and `stop` can end it before its time. Only if it has worked for all of them, that is what the exception says."""
    with getattr(jobs, "lock", suppress()):
        if getattr(jobs, "over", False) or mark is not None and mark in getattr(jobs, "gone", ()):
            raise sp.TimeoutExpired(cmd, 0)
        job = sp.Popen(limited(cmd, seconds), stdout=sp.PIPE, stderr=sp.PIPE, text=True)
        if isinstance(jobs, Jobs):
            job.mark = mark
            jobs.add(job)
    try:
        out, err = job.communicate(timeout=by_the_wall(seconds))
    except sp.TimeoutExpired:
        job.kill()
        job.communicate()
        raise
    finally:
        if isinstance(jobs, Jobs):
            with jobs.lock:
                jobs.discard(job)
    if late(job.returncode):
        raise sp.TimeoutExpired(cmd, seconds)
    if (getattr(jobs, "over", False) or mark is not None and mark in getattr(jobs, "gone", ())) and job.returncode < 0:
        raise sp.TimeoutExpired(cmd, 0)
    return sp.CompletedProcess(cmd, job.returncode, out, err)


def remembered(path, work, final):
    """`work(said)` gives an answer, and `final(answer)` says if more time could not change it. Gives the answer, and if it was there already."""
    was = read(path) or {}
    if "got" in was:
        return was["got"], True
    said = Said(was.get("said"))
    got = work(said)
    write(path, {"got": got} if not said.late or final(got) else {"said": said.parts})
    return got, False
