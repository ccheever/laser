"""Work in processes of their own, so that all of it takes as long as the longest part. LLP 0068.038.001.

Threads don't do that, because only one of them at a time can run Python. A process that is forked has all that was read so far, and hands back what it makes of it. If there is none to be had, or if
it comes to a bad end, the first process does that work itself, and says what is wrong as it always did. Nobody is forked while threads are at work: what one of them holds at that moment would never be free again.

Each is the head of a group with all that it starts, so that one signal ends all of them. If the first process is killed, they notice and end as well."""
import atexit
import gc
import io
import os
import pickle
import queue
import select
import signal
import sys
import threading
import time
from contextlib import suppress

AT_WORK, ASKS = set(), b"?"                                 # what one of them says when it waits for us. No answer begins like that
INSIDE = [False]                                            # in one of them, where nobody starts a group of his own


def listen(ear, heard):
    """What the first process says to this one. If that is gone, nobody wants to know any more."""
    with suppress(Exception):
        heard.put(pickle.load(ear))
        ear.read()                                          # until it has the answer, and then this one is no more
    os.killpg(0, signal.SIGKILL)


class Beside:
    """`job(told)` in a process of its own. `told()` waits there for what `end` is given here."""

    def __init__(self, job):
        self.job, self.child = job, None
        if not hasattr(os, "fork") or threading.active_count() > 1:
            return
        pipes = []
        try:
            pipes += os.pipe()                              # what it says to us
            pipes += os.pipe()                              # and what we say to it
            pid = os.fork()
        except OSError:                                     # there are as many as there may be
            for x in pipes:
                os.close(x)
            return
        ours, out, in_, theirs = pipes
        if pid == 0:
            bad = 1
            try:
                os.close(ours)
                os.close(theirs)
                os.setpgid(0, 0)
                INSIDE[0] = True
                gc.disable()                                # to look through all that was read would only make a copy of it
                sys.stderr = said = io.StringIO()
                heard = queue.SimpleQueue()
                threading.Thread(target=listen, args=(os.fdopen(in_, "rb"), heard), daemon=True).start()
                got = pickle.dumps((job(lambda: os.write(out, ASKS) and heard.get()), said.getvalue()), pickle.HIGHEST_PROTOCOL)
                with os.fdopen(out, "wb") as f:
                    f.write(got)
                bad = 0
            finally:                                        # nothing of the first process ends here, and what went wrong goes wrong there once more
                os._exit(bad)
        os.close(out)
        os.close(in_)
        with suppress(OSError):
            os.setpgid(pid, pid)                            # both do it, so it is done whoever comes first
        self.child, self.pipes = pid, [os.fdopen(ours, "rb"), os.fdopen(theirs, "wb")]
        AT_WORK.add(self)

    def end(self, what=None, until=None):
        """What it has made. It is told `what`, if it asks. None if at `until`, by `time.monotonic()`, it isn't done and doesn't wait for us either."""
        if self.child:
            ours, theirs = self.pipes
            with suppress(OSError):
                pickle.dump(what, theirs)
                theirs.flush()
            if until and not select.select([ours], [], [], max(0, until - time.monotonic()))[0]:
                return self.stop()
            got = ours.read()
            if self.gone() == 0:
                got, said = pickle.loads(got.removeprefix(ASKS))
                sys.stderr.write(said)
                return got
        return self.job(lambda: what)

    def gone(self):
        """How it ended. Only then the pipes are closed, because it takes that for our end."""
        AT_WORK.discard(self)
        child, self.child = self.child, None
        code = os.waitpid(child, 0)[1]
        for x in self.pipes:
            with suppress(OSError):
                x.close()
        return code

    def stop(self):
        """Nobody wants to know any more."""
        for kill in os.killpg, os.kill:                     # as nobody has waited for it yet, that number is still its own
            with suppress(OSError):
                kill(self.child, signal.SIGKILL)
        self.gone()


@atexit.register
def stop_all():
    for x in list(AT_WORK):
        x.stop()


def side_by_side(job, lots):
    """What `job(lot)` gives for each of these."""
    begun = [Beside(lambda told, lot=lot: job(lot)) for lot in lots]
    return [x.end() for x in begun]
