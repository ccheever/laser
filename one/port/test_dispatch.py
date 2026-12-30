"""All targets remain ordinary direct calls, with a checked fallback."""
from pathlib import Path
import os
import subprocess as sp
import tempfile
from dispatch import expand, LASER, HERE
from cycles import changes

def test(folder):
    source = folder / "route.lsr"

    def check(text, mode="build", *flags, ok=True, want=""):
        source.write_text(text)
        result = sp.run([*LASER, mode, source, *flags], cwd=folder, text=True, capture_output=True,
                        env=dict(os.environ, LASER_CACHE=str(folder / "cache")), timeout=60)
        report = result.stdout + result.stderr
        assert (result.returncode == 0) == ok and want in report, (result.returncode, report)
        return report

    for bad in ([], ["a", "a"], ["a\n"]):
        try:
            expand(bad)
        except ValueError:
            continue
        raise AssertionError("invalid input accepted")
    template = expand(["first", "other"])
    template = template.replace("extern fn first(x: u32) -> u32", "fn first(x: u32) -> u32: return x")
    pure = template.replace("extern fn other(x: u32) -> u32", "fn other(x: u32) -> u32: return x +% 1")
    check(pure, "build", "-o", "out.c")
    check(pure, "effects", "route", want="no boundary seen")
    check(template, "effects", "route", want="route -> extern other")
    check(template, "build", "--allow", "none", "-o", "bad.c", ok=False, want="other")
    check(pure.replace("fn other(x: u32)", "fn other(x: u64)"), "build", "-o", "bad.c", ok=False, want="u64")
    check(pure, "stops", "route", want="1 of 1 functions fail no check")
    broken = pure.replace("return x +% 1", "return x + 1")
    # A closed caller alone says nothing about the target's own arithmetic.
    check(broken, "stops", "route", want="1 of 1 functions fail no check")
    path = check(broken, "stops", "--explain", "route", ok=False, want="route -> other")
    assert "the result does not fit" in path and "body visible, open" in path
    law = "\nlaw works(x: u32): assert route(1, x) == x +% 1\n"
    check(pure + law, "ask", "works", "--seconds", "0.03", "--seed", "4")
    check(pure.replace("return x +% 1", "return x") + law, "ask", "works", "--seconds", "0.03", "--seed", "4", ok=False, want="works")
    old = folder / "prior.lsr"
    old.write_text(pure)
    source.write_text(pure.replace("return x +% 1", "return route(1, x)"))
    assert any("other -> route -> other" in x for x in changes(old, source))
    cage = (HERE.parents[1] / "r/tests/who_holds.txt").read_text().split("--------\n")[0].split("\n\n", 1)[1]
    (folder / "cage.lsr").write_text(cage)
    hold = """use cage
fn choose(edit m: Cage, k: u32) -> u32:
	match k:
		0: return 0
		1: return u32(m.run(0))
		_: return 0
pub fn entry(edit m: Cage, k: u32) -> u32:
	let item = m.made()
	let n = m.choose(k)
	return m.part(item, 0) +% n
"""
    check(hold, "build", "-o", "bad.c", ok=False, want="nobody held")
    check(hold.replace("u32(m.run(0))", "0"), "build", "-o", "ok.c")
    print("Closed dispatch controls passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        test(Path(d))
