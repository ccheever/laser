"""Which of the fourteen can be said today? python3 -B run.py. If one gets another form than here, change it in asks.txt."""
import subprocess as sp, sys, tempfile
from pathlib import Path
HERE = Path(__file__).resolve().parent


def main():
    asks, can = (HERE / "asks.txt").read_text().split("-------- ")[1:], 0
    with tempfile.TemporaryDirectory() as d:
        for ask in asks:
            head, text = ask.split("\n", 1)
            Path(d, "ask.lsrr").write_text(text)
            done = sp.run([sys.executable, "-B", HERE.parents[2] / "r/laser.py", "build", "ask.lsrr", "-o", "ask.dylib"], cwd=d, capture_output=True, text=True)
            said = (done.stdout + done.stderr).strip().splitlines()
            yes = done.returncode == 0 and "without these instructions" not in done.stdout + done.stderr
            can += yes
            print(f"{'yes' if yes else 'no '} {head}" + (f"  ({said[-1][:110]})" if said and not yes else ""))
    print(f"{can} of {len(asks)}")


main()
