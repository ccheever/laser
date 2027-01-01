"""The text of every question that `stops` asks about a program, as it is asked, without the prelude that all of them share. No prover runs.

    python3 -B one/meets/questions.py PROGRAM.lsr OUT.pickle [PROCESSES]        {function: compressed text}"""
import pickle
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "r"))
sys.setrecursionlimit(20000)
import laser  # noqa: E402
import names  # noqa: E402
import stops  # noqa: E402
from question import prelude, written  # noqa: E402


def questions(path, processes=4):
    names.AT_ONCE[0] = processes
    plain = stops.Plain(Path(path))
    if not plain.errors:
        stops.look_at_all(plain)
    if plain.errors:
        raise SystemExit("\n".join(f"{plain.where(e.at)}: {e.what}" for e in plain.errors[:20]))
    g, first, out = stops.Model(Path(path), plain), prelude(), {}
    fns = g.fns("fn", "pub")
    for d, (text, *_) in zip(fns, written(g, fns, lambda text: None)):
        if text:
            same = stops.asked_as(laser.CBMC, text)[1]
            out[str(d[2])] = zlib.compress((same[len(first):] if same.startswith(first) else same).encode(), 1)
    return out


if __name__ == "__main__":
    got = questions(sys.argv[1], int((sys.argv[3:] or ["4"])[0]))
    Path(sys.argv[2]).write_bytes(pickle.dumps(got))
    print(len(got), "questions")
