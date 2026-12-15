import os, pathlib, subprocess
d = pathlib.Path(os.environ["LANE_ROOT"]) / "scratch"
src = (d/"tests.lsrk").read_text()
for old, new in [
    ("c==69 or c==101", "c==101"),
]:
    assert src.count(old) == 1, old
    path = d/"bad.lsrk"
    path.write_text(src.replace(old, new))
    p = subprocess.run([os.environ["LASER"], "test", path, "--target=native64"], capture_output=True, text=True)
    log = p.stdout + p.stderr
    assert p.returncode and "FAIL test_num_" in log, log
    print(old, "->", new, next(line for line in log.splitlines() if "FAIL" in line))
