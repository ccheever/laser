"""Work in processes of their own, so that all of it takes as long as the longest part. LLP 0068.038.001.

Threads don't do that, because only one of them at a time can run Python. A process that is forked has all that was read so far, and hands back what it makes of it. If there is none to be had, or if
it comes to a bad end, the first process does that work itself, and says what is wrong as it always did. Nobody is forked while threads are at work: what one of them holds at that moment would never be free again."""
import atexit
import gc
import io
import os
import pickle
import select
import signal
import sys
import threading
import time
from contextlib import suppress

AT_WORK = set()


class Beside:
    """`job(told)` in a process of its own. `told()` waits there for what `end` is given here."""

    def __init__(self, job):
        self.job, self.child = job, None
        if not hasattr(os, "fork") or threading.active_count() > 1:
            return
        ours, out = os.pipe()                               # what it says to us
        in_, theirs = os.pipe()                             # and what we say to it
        try:
            pid = os.fork()
        except OSError:                                     # there are as many as there may be
            for x in ours, out, in_, theirs:
                os.close(x)
            return
        if pid == 0:
            bad = 1
            try:
                os.close(ours)
                os.close(theirs)
                gc.disable()                                # to look through all that was read would only make a copy of it
                sys.stderr = said = io.StringIO()
                got = pickle.dumps((job(lambda: pickle.load(os.fdopen(in_, "rb"))), said.getvalue()), pickle.HIGHEST_PROTOCOL)
                with os.fdopen(out, "wb") as f:
                    f.write(got)
                bad = 0
            finally:                                        # nothing of the first process ends here, and what went wrong goes wrong there once more
                os._exit(bad)
        os.close(out)
        os.close(in_)
        self.child, self.pipes = pid, [os.fdopen(ours, "rb"), os.fdopen(theirs, "wb")]
        AT_WORK.add(self)

    def end(self, what=None, until=None):
        """What it has made. It is told `what`, if it asks. None if it isn't done at `until`, by `time.monotonic()`."""
        if self.child:
            ours, theirs = self.pipes
            with suppress(OSError), theirs:
                pickle.dump(what, theirs)
            if until and not select.select([ours], [], [], max(0, until - time.monotonic()))[0]:
                return self.stop()
            got = ours.read()
            if self.gone() == 0:
                got, said = pickle.loads(got)
                sys.stderr.write(said)
                return got
        return self.job(lambda: what)

    def gone(self):
        """How it ended."""
        AT_WORK.discard(self)
        for x in self.pipes:
            with suppress(OSError):
                x.close()
        child, self.child = self.child, None
        return os.waitpid(child, 0)[1]

    def stop(self):
        """Nobody wants to know any more."""
        os.kill(self.child, signal.SIGKILL)                 # as nobody has waited for it yet, that number is still its own
        self.gone()


@atexit.register
def stop_all():
    for x in list(AT_WORK):
        x.stop()


def side_by_side(job, lots):
    """What `job(lot)` gives for each of these."""
    begun = [Beside(lambda told, lot=lot: job(lot)) for lot in lots]
    return [x.end() for x in begun]
