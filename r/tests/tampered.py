"""Does the judge refuse proofs that somebody has changed, and right proofs for wrong blocks? python3 -B tests/tampered.py

It fails if a wrong block gets a yes. Of the changed proofs a few are still proofs of the same thing: a line has another number that nobody
uses, or is there twice, or a question that is settled by itself is asked with the others too (`alone`). A yes is right for those."""
import random, shutil, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
import blocks, judge, lower
from check_blocks import TEXT, changed
from program import Program


def core(text, name, k, d):
    (d / "p.lsrr").write_text(text)
    g = Program(d / "p.lsrr")
    return lower.Program(g, g.decls[name], [(b[3], b[4]) for b in g.turned[name] if b[3] == k]).text()


def says(at):
    return sp.run([judge.TOOL, "judge", at / "program", at, "x"], capture_output=True, text=True).stdout.split("\n")[0]


def change(r, text):
    """One small change somewhere in a certificate."""
    lines = text.splitlines(keepends=True)
    k = r.randrange(len(lines))
    words = lines[k].split(" ")
    how = r.choice(("a line less", "a line twice", "a number more", "a sign", "a number less", "the end", "alone"))
    if how == "a line less":
        del lines[k]
    elif how == "a line twice":
        lines.insert(k, lines[k])
    elif how == "a number more":
        n = r.randrange(len(words))
        words[n] = str(int(words[n]) + 1) if words[n].strip().lstrip("-").isdigit() else words[n] + "1"
        lines[k] = " ".join(words)
    elif how == "a sign":
        n = r.randrange(len(words))
        words[n] = words[n][1:] if words[n][0] == "-" else "-" + words[n]
        lines[k] = " ".join(words)
    elif how == "a number less":
        del words[r.randrange(len(words))]
        lines[k] = " ".join(words)
    elif how == "the end":
        lines = lines[:-1]
    else:
        return how, text[5:] if text.startswith("alone") else "alone" + text
    return how, "".join(lines)


def main():
    r, got, wrong = random.Random(11), {}, []
    with tempfile.TemporaryDirectory() as d, ThreadPoolExecutor(6) as pool:
        d = Path(d)
        jobs = []
        for name, k in (("find", 16), ("copy", 16), ("bump", 16)):
            say, at, _ = judge.ask(core(TEXT, name, k, d), at=d / name)
            assert say == "yes", say
            certs = sorted(at.glob("*.lrat"))
            for n in range(60):
                to = d / f"{name}{n}"
                shutil.copytree(at, to)
                p = to / r.choice(certs).name
                before = p.read_text()
                how, after = change(r, before)
                if after != before:
                    p.write_text(after)
                    jobs.append((how, to))
            for n in range(10):                             # the proof of another question
                to = d / f"{name}x{n}"
                shutil.copytree(at, to)
                a, b = r.sample(certs, 2)
                if a.read_text() != b.read_text():
                    (to / a.name).write_text(b.read_text())
                    jobs.append(("another one's proof", to))
            for n, m in enumerate(m for m in blocks.WRONG if m[0] == f"{name} {k}" and m[3] is not None):
                to = d / f"{name}w{n}"                      # a wrong block with the proofs of the right one
                shutil.copytree(at, to)
                (to / "program").write_text(core(changed(m)[2], name, k, d))
                jobs.append(("a wrong block", to))
        for (how, at), say in zip(jobs, pool.map(lambda j: says(j[1]), jobs)):
            yes, all_ = got.get(how, (0, 0))
            got[how] = yes + (say == "yes"), all_ + 1
    for how, (yes, all_) in got.items():
        print(f"{how}: {all_ - yes} of {all_} refused")
    sys.exit(got["a wrong block"][0] > 0)


main()
