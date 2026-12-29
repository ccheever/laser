"""What the runs of a `build --tried` left behind in the folder LASER_RUNS, put together: which sums went round, and which arms nobody took."""
import re
from collections import Counter
from pathlib import Path


def read(folder):
    arms, rounds, first, runs = Counter(), {}, {}, 0
    for f in sorted(Path(folder).glob("*.run")):
        for line in f.read_text().split("\n"):
            if m := re.fullmatch(r"(\d+) runs", line):
                runs += int(m[1])
            elif m := re.fullmatch(r"(.+):(\d+) (\d+) (\d+)", line):
                arms[m[1], int(m[2]), int(m[3])] += int(m[4])
            elif m := re.fullmatch(r"(.+):(\d+) (-?\d+ .% -?\d+) (\d+) (\d+) .*", line):
                k = m[1], int(m[2])
                far, near = rounds.get(k, (0, 0))
                rounds[k] = far + int(m[4]), near + int(m[5])
                first.setdefault(k, m[3])
    return runs, arms, rounds, first


def depth(line):
    return len(line) - len(line.lstrip("\t"))


def told(folder, texts):
    """`texts`: the lines of each file by its name. What is in none of them, as the library, is left out."""
    runs, arms, rounds, first = read(folder)
    if not runs:
        return [f"{folder} has no run. A program built with `--tried` leaves one there if LASER_RUNS={folder} is in its environment"]
    out = [f"{runs} runs"]
    say = lambda f, n: texts[f][n - 1].strip() if n <= len(texts[f]) else ""
    went = sorted(k for k, (far, _) in rounds.items() if far and k[0] in texts)
    out += [f"\nSums that went round, with their first two numbers ({len(went)}):"] + [f"  {f}:{n}  {first[f, n]}, {sum(rounds[f, n])} times  {say(f, n)}" for f, n in went]
    # An arm says all that is in it, and a function that never ran all of its arms.
    never, whole, got = [], [], {}
    for (f, n, k), times in arms.items():
        if f in texts:
            got.setdefault(f, {}).setdefault(n, {})[k] = times
    for f in sorted(got):
        lines, said = ["", *texts[f]], 0                    # said: up to which line all of it is on the list already
        for n in sorted(got[f]):
            if n <= said or all(got[f][n].values()):
                continue
            first_ = got[f][n].get(0, 1)                    # what C leaves out, as nobody can get there, isn't counted at all
            d = depth(lines[n])
            head = next((i for i in range(n - 1, 0, -1) if lines[i].split("//")[0].strip()), 0)
            begins = depth(lines[head]) < d                 # an arm of several lines, and others may stand behind a `:` in its first one
            if begins and not first_:
                said = next((i - 1 for i in range(n, len(lines)) if lines[i].strip() and depth(lines[i]) < d), len(lines) - 1)
            if m := not first_ and depth(lines[head if begins else n]) == 0 and re.match(r"(?:pub |inline |ships )*fn (\w+)", lines[head if begins else n]):
                whole.append(f"  {f}:{head if begins else n}  {m[1]}")
            else:
                over = lines[head].split("//")[0].strip() + "  " if begins and not first_ else ""
                never.append(f"  {f}:{n}  {over}{lines[n].strip()}"[:200])
    many = sum(len(x) for f in got for x in got[f].values())
    return [*out, f"\nFunctions that never ran ({len(whole)}):", *whole, f"\nArms that nobody took ({len(never)}, and {many} arms are counted):", *never]
