"""A trace of a requested collection, deterministic resource budgets and an external backstop."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

HERE = Path(__file__).resolve().parent


def test(folder):
    sp.run([sys.executable, "-B", HERE.parents[1] / "r/laser.py", "build",
            HERE / "service.lsr", "-o", "service.c"], cwd=folder, check=True)
    sp.run(["clang", "-O0", "-w", "-fsanitize-coverage=trace-pc-guard,no-prune",
            "-c", "service.c"], cwd=folder, check=True)
    sp.run(["clang", "-O2", HERE / "watch.c", "service.o", "-o", "run"], cwd=folder, check=True)

    def expect(mode, a, b=0, policy=0, at=0, budget=4, why=None):
        result = sp.run(["./run", mode, *map(str, (a, b, policy, at, budget))], cwd=folder,
                        capture_output=True, text=True, timeout=2)
        if why:
            assert result.returncode == 19 and result.stderr.startswith(why), result
            return
        assert result.returncode == 0, result
        work, served, edges, depth, used = map(int, result.stdout.split())
        assert edges and not depth
        if mode == 'p':
            assert work == a + b and served == int(at < work)
        if mode == 's':
            assert used == a + b

    for offset in range(8):
        expect("p", 4, 4, 0, offset, 1)
        expect("p", 4, 4, 3, offset, 4)
    expect("p", 4, 4, 3, 4, 3, "collection overdue")
    expect("p", 3, 2, 1, why="collection overdue")
    expect("p", 5, policy=2, why="collection overdue")
    expect("p", 1, policy=1, why="pending at return")
    expect("p", 8, policy=1, at=9)
    expect("s", 4095, 1)
    expect("s", 4096, 1, why="byte budget")
    expect("s", 1, 2147483647, why="byte budget")
    expect("f", 8)
    expect("f", 9, why="depth budget")
    expect("e", 2000, why="edge budget")
    try:
        expect("x", 1)
    except sp.TimeoutExpired:
        print("28 controls including external host timeout")
    else:
        raise AssertionError("uninstrumented host returned")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        test(folder)
