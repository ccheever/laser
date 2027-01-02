"""All that S writes without being asked for lies in one folder, LASER_CACHE, and what stays there is never more than LASER_CACHE_MB, 64 if nobody says: however large a program is, how many there are, and how often
one is changed, broken off or killed. LLP 0068.006.

- What is worth keeping is named by what it was made of, so all copies of a program share it. What was used longest ago goes first.
- What a command needs for a moment lies in `now`, in a folder of its own, and there Clang, the linker and the prover leave their things too. It is locked as long as the command runs, and each command deletes
  those that nobody holds any more. So a lock that dies with its process says who has been killed, and no number of a process that may belong to somebody else by now.
- Nobody waits long for a command that was stopped, by Ctrl-Z or a debugger. Only files that are named as ours are ever deleted: somebody may have said LASER_CACHE and meant a folder with other things in it.
- It never takes more than a hundredth of what is free. On a full disk nothing is kept, and all works as before, only slower."""
import atexit
import fcntl
import io
import os
import re
import shutil
import sys
import tempfile
import threading
import time
from contextlib import suppress
from pathlib import Path

NAMED = re.compile(r"([0-9a-f]{32,64}(\.[a-z]+)+|clang)(\.\d+-\d+)?")   # what is kept, and what was on its way there when somebody was killed
ROOM = 1 << 30                                              # what a large program may need for a moment
OURS, KEPT = {"pid": 0}, []                                 # what this command has kept and not counted yet. Its helpers count at once, because nobody asks them when they end
SAW = [None]                                                # what the files of the program say, once `begin` has been called
OUTSIDE = [None]                                            # the TMPDIR of whoever called us


def cache():
    where = os.environ.get("LASER_CACHE")
    return Path(where) if where else Path.home() / ("Library/Caches/laser-s" if sys.platform == "darwin" else ".cache/laser-s")


def most():
    """How many bytes may be kept."""
    said = os.environ.get("LASER_CACHE_MB") or "64"
    try:
        asked = int(max(0, min(float(said), 1 << 40)) * (1 << 20))
    except ValueError:                                      # also for `nan`
        sys.exit(print(f"LASER_CACHE_MB is a number of megabytes, and not {said!r}", file=sys.stderr) or 2)
    try:
        return min(asked, shutil.disk_usage(cache()).free // 100)
    except OSError:
        return asked


def keep(path, data):
    """All of it or nothing, also if somebody else writes the same. If it can't be kept, the next one works it out again."""
    if len(data) > most() // 4:                             # it would only drive out all the rest
        return
    new, more, helper = path.with_name(f"{path.name}.{os.getpid()}-{threading.get_ident()}"), -(-len(data) // 4096) * 4096, os.getpid() != OURS["pid"]
    if helper:                                              # it can be killed by the one who has started it, who then goes on, so that nobody sweeps. So it says first what it is about to write. And
        count(more)                                         # once more below, because somebody who looks while a file gets its name may not see it
    try:
        path.parent.mkdir(parents=True, exist_ok=True)
        new.write_bytes(data)
        new.replace(path)
    except OSError:
        with suppress(OSError):
            new.unlink()
        return
    if helper:
        count(more)
        return
    KEPT.append(more)
    if sum(KEPT) >= most() // 64:
        count(uncounted())


def uncounted():
    n = 0
    with suppress(IndexError):
        while True:
            n += KEPT.pop()                                 # one by one, as several threads may be at it
    return n


def count(more):
    """How much there is stands in a file that one at a time may change, so nobody has to look through the folder but when it gets full. A command that was killed may have written what it hasn't counted.
    So whoever finds that out deletes the file, and the next one counts anew.
    The number is never too small. A file that takes the place of another one counts in full, and one that was seen in the folder before its turn came counts twice. When that says it is full, somebody looks, and then it is right again.
    Who subtracts what was replaced can do so after somebody has looked, and then nobody ever finds out."""
    try:
        with alone() as one:
            said = one.read()
            much = int(said) + more if said.isdigit() else None
            if much is None or much > most() * 7 // 8:
                much = tidy()
            write(one, str(max(much, 0)))
    except OSError:
        tidy()


def alone():
    """The file `one`, for as long as nobody else has it. Who has it needs some milliseconds. If it takes a second, somebody was stopped while they had it. Then there is a new one, and what they write is lost."""
    (cache() / "now").mkdir(parents=True, exist_ok=True)
    for last in False, True:
        one = os.fdopen(os.open(cache() / "now" / "one", os.O_CREAT | os.O_RDWR, 0o666), "r+")
        try:
            held(one.fileno(), 1)
            return one
        except OSError:
            one.close()
            if last:
                raise
            forget()


def forget():
    """Nobody knows how much there is."""
    with suppress(OSError):
        os.unlink(cache() / "now" / "one")


def write(one, what):
    one.seek(0)
    one.truncate()
    one.write(what)


def tidy():
    """Throw away what was used longest ago, down to three quarters. Gives how much is left."""
    limit, files = most(), []
    with suppress(OSError), os.scandir(cache()) as all_:
        for e in all_:
            with suppress(OSError):
                if NAMED.fullmatch(e.name) and e.is_file(follow_symlinks=False):
                    s = e.stat(follow_symlinks=False)
                    files.append((s.st_mtime, s.st_blocks * 512, e.path))
    much = sum(x[1] for x in files)
    if much > limit * 7 // 8:
        for _, size, p in sorted(files):
            if much <= limit * 3 // 4:
                break
            with suppress(OSError):
                os.unlink(p)
            much -= size
    return much


def text_of(path, errors=None):
    """What a file of the program says. A command reads each once. So all that it does is about the same text, and so is what it keeps, also if somebody saves another one meanwhile."""
    at, saw = os.path.realpath(path), {} if SAW[0] is None else SAW[0]
    if at not in saw:
        saw[at] = Path(path).read_bytes()
    try:
        return io.TextIOWrapper(io.BytesIO(saw[at]), encoding="utf-8", errors=errors).read()
    except UnicodeDecodeError:
        for i, line in enumerate(saw[at].split(b"\n")):
            try:
                line.decode()
            except UnicodeDecodeError as e:
                raise NotText(f"{Path(path).name}:{i + 1}: a program is UTF-8, and the byte 0x{line[e.start]:02x} behind `{line[:e.start].decode()[-20:]}` is no part of that") from None
        raise


class NotText(ValueError):
    """This file can't be read as a program."""


def move(new, to):
    """What is finished goes where it belongs, all of it at once. Whoever has the old one open keeps that."""
    to = Path(os.path.realpath(to))
    if to.exists() and not to.is_file():                    # /dev/stdout
        return to.write_bytes(new.read_bytes())
    beside = to.with_name(f".{to.name}.{os.getpid()}")
    try:
        try:
            os.replace(new, to)
        except OSError:                                     # that is on another disk
            shutil.copy(new, beside)
            os.replace(beside, to)
    except PermissionError:                                 # nobody may make files there, but this one may be written
        to.write_bytes(new.read_bytes())
    finally:
        beside.unlink(missing_ok=True)


def was_kept(path):
    """The bytes, or None. Somebody else may throw it away at any time, so nobody asks first if it is there."""
    try:
        data = path.read_bytes()
    except OSError:
        return None
    with suppress(OSError):
        os.utime(path)                                      # what was used longest ago goes first
    return data


def have(kept, to):
    """What was kept, under a name of our own, so that nobody can throw it away while we need it. Is it there?"""
    try:
        with suppress(OSError):
            os.utime(kept)
        try:
            os.link(kept, to)
        except FileNotFoundError:
            return False
        except OSError:                                     # that is on another disk
            shutil.copyfile(kept, to)
    except OSError:
        return False
    return True


def begin():
    """From here on all that is needed for a moment lies in a folder of our own, for every program that we start as well."""
    SAW[0] = {}
    at, OUTSIDE[0] = cache() / "now", os.environ.get("TMPDIR")
    try:
        at.mkdir(parents=True, exist_ok=True)
        if (free := shutil.disk_usage(at).free) < ROOM and free < shutil.disk_usage(tempfile.gettempdir()).free:
            return elsewhere()                              # the other one is on another disk, that has more
        for p in at.glob("laser-*"):
            sweep(p)
        new = Path(tempfile.mkdtemp(dir=at, prefix="new-"))
        lock = os.open(new / "held", os.O_CREAT | os.O_RDWR)
        held(lock, 0)
        mine = new.rename(at / f"laser-{new.name[4:]}")     # it gets the name that others look for once it is held. So one with that name that nobody holds is always one that is left
        for p in at.glob("new-*"):                          # somebody was killed between these lines
            with suppress(OSError):
                if p.stat().st_mtime < time.time() - 3600:
                    shutil.rmtree(p, ignore_errors=True)
    except OSError:                                         # then in the folder of the system, as everybody does
        return elsewhere()
    os.register_at_fork(after_in_child=lambda: let_go(lock, mine))
    os.environ["TMPDIR"] = tempfile.tempdir = str(mine)
    OURS["pid"] = os.getpid()
    atexit.register(end, mine)
    with suppress(OSError):                                 # somebody may have lowered the limit, or the disk is full by now
        said = (at / "one").read_text() if (at / "one").exists() else ""
        if not said.isdigit() or int(said) > most():
            count(0)


def elsewhere():
    """Python writes a file to see if a folder is good, and takes the next one if not. A compiler doesn't look: LLVM's would still go to the full disk that `TMPDIR` names."""
    with suppress(OSError):
        os.environ["TMPDIR"] = tempfile.gettempdir()


def let_go(lock, mine):
    """A helper that outlives us doesn't hold our folder. Its own helpers have another file under that number."""
    with suppress(OSError):
        if os.path.samestat(os.fstat(lock), os.stat(mine / "held")):
            os.close(lock)


def held(lock, seconds):
    """Take a lock, or give up after so long."""
    until = time.monotonic() + seconds
    while True:
        try:
            return fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            if time.monotonic() >= until:
                raise
        time.sleep(0.002)


def sweep(p):
    """Delete the folder of a command that has been killed. What it has kept may not be counted, and somebody who sweeps can be killed as well. So first nobody knows how much there is, and then the folder goes."""
    try:
        lock = os.open(p / "held", os.O_RDWR)
        try:
            held(lock, 0)
        finally:
            os.close(lock)
    except FileNotFoundError:                               # it has just come to its end and is deleting this itself, or was killed while it did
        return shutil.rmtree(p, ignore_errors=True)
    except OSError:                                         # somebody works in there
        return
    forget()
    shutil.rmtree(p, ignore_errors=True)


def end(mine):
    if os.getpid() == OURS["pid"]:
        if KEPT:
            count(uncounted())
        shutil.rmtree(mine, ignore_errors=True)


def outside(**more):
    """The environment for a program that isn't ours."""
    env = {**os.environ, **more}
    if OUTSIDE[0] is None:
        env.pop("TMPDIR", None)
    else:
        env["TMPDIR"] = OUTSIDE[0]
    return env
