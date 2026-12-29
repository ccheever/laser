# What a build of all twelve costs: processor time, bytes written to files, size of what comes out.
#   builds.py FOLDER_FOR_TEMPORARY_FILES
import os, resource, shutil, statistics, subprocess, sys, tempfile, threading

here = os.path.dirname(os.path.abspath(__file__))
laser = os.path.join(here, "../../r/laser.py")
rustc = subprocess.run(["rustup", "which", "rustc"], capture_output=True, text=True).stdout.strip()
rust = [rustc, "--edition", "2024", "--crate-type", "cdylib", "--crate-name", "plain", "-C", "opt-level=3", "-C", "panic=abort", here + "/rust/lib.rs", "-o"]
sides = {
    "laser": ["python3", "-B", laser, "build", here + "/s/all.lsrr", "-o"],
    "rust": rust,
    "rust_checked": rust[:-1] + ["-C", "overflow-checks=on", "-o"],
}
def files(top, seen):                                   # the largest size that each file ever had
    for folder, _, names in os.walk(top):
        for n in names:
            try: s = os.stat(os.path.join(folder, n))
            except OSError: continue
            seen[s.st_ino, n] = max(seen.get((s.st_ino, n), 0), s.st_size)
def build(command, watch):
    top = tempfile.mkdtemp(dir=sys.argv[1])
    out = top + "/out.dylib"
    env = dict(os.environ, TMPDIR=top + "/")
    seen, done = {}, threading.Event()
    def look():
        while not done.is_set(): files(top, seen)
    if watch: threading.Thread(target=look).start()
    a = resource.getrusage(resource.RUSAGE_CHILDREN)
    subprocess.run(command + [out], env=env, check=True)
    b = resource.getrusage(resource.RUSAGE_CHILDREN)
    done.set()
    files(top, seen)
    size = os.path.getsize(out)
    shutil.rmtree(top, ignore_errors=True)
    return b.ru_utime - a.ru_utime + b.ru_stime - a.ru_stime, sum(seen.values()), size, seen

cpu = {s: [] for s in sides}
for k in range(5):
    for s in (list(sides) if k % 2 == 0 else list(sides)[::-1]): cpu[s].append(build(sides[s], False)[0])
print("side,cpu_seconds_median,cpu_seconds,bytes_written,files,library_bytes")
for s in sides:
    _, wrote, size, seen = max((build(sides[s], True) for _ in range(3)), key=lambda r: r[1])
    print(f"{s},{statistics.median(cpu[s]):.3f},{' '.join(f'{c:.3f}' for c in cpu[s])},{wrote},{len(seen)},{size}")
