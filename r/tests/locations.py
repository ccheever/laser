"""Current port diagnostic reductions and their controls. @ref LLP 0068.036.002#trial

These are independently written programs, not copies of the port. Run python3 -B r/tests/locations.py.
"""
import os
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = HERE.parent / "laser.py"
BODY = "use cage\nfn body(m: Cage, t: u32) -> u32: return m.part(t, 0)\n"
A = """use cage
use helper
fn caller(edit m: Cage) -> u32:
	let owner = m.made()
	with m.hold(mark(owner)):
		let item = m.body(owner)
		let ignored = m.run(0)
		return m.part(item, 0)
"""
B = """use cage
fn caller(edit m: Cage, change: bool) -> u32:
	let owner = m.made()
	with m.hold(mark(owner)):
		let item = m.part(owner, 0) held by owner
		if change:
			m.put(owner, 0, 0)
		else:
			let plain number = 1
		let ignored = m.run(0)
		return m.part(item, 0)
"""
INNER = """use cage
fn inner(edit m: Cage, key: u32) -> u32:
	let ignored = m.run(0)
	return m.part(key, 0)
fn middle(edit m: Cage, key: u32) -> u32: return m.inner(key)
"""
C = "use cage\nuse helper\npub fn entry(edit m: Cage, key: u32) -> u32: return m.middle(key)\n"
D = """use cage
record Bound: n: u32
record Other: n: u32
fn caller(edit m: Cage, this: Bound) -> u32:
	var current = this
	for plain i in 0..<2:
		let ignored = m.run(0)
		current = Bound(n: m.part(current.n, 0))
	return current.n
"""
E = {"main": "use one\nuse two\npub fn go(x: u32) -> u32: return first(x) +% second(x)\n",
     "one": "use common\nfn first(x: u32) -> u32: return next(x)\n",
     "two": "use common as c\nfn second(x: u32) -> u32: return c_next(x)\n",
     "common": "extern fn foreign(x: u32) -> u32\nfn next(x: u32) -> u32: return foreign(x)\n"}


def moved(folder):
    """A previously checked declaration moved, but no line inside it changed."""
    sys.path.insert(0, str(TOOL.parent))
    import held
    os.environ["LASER_CACHE"] = str(folder / "held")
    path = folder / "main.lsr"
    for prefix, shift in (("", 0), ("// moved\n\n", 2), ("", 0)):
        path.write_text(prefix + B)
        current = held.anew(path)
        cached = held.once_more(path)
        assert current and current == cached, (current, cached)
        assert f"write at main.lsr:{7 + shift}" in current[0], current
        assert f"held by owner` at main.lsr:{5 + shift}" in current[0], current


def main():
    cage = (HERE / "who_holds.txt").read_text().split("--------\n")[0].split("\n\n", 1)[1]
    checked = 0
    with tempfile.TemporaryDirectory(prefix="laser-locations-") as td:
        root = Path(td)

        def build(files, want, clues=(), prefix="", name="main", errors=1, absent=()):
            nonlocal checked
            folder = root / str(checked)
            folder.mkdir(mode=0o700)
            (folder / "cage.lsr").write_text(cage)
            for n, text in files.items():
                (folder / f"{name if n == 'main' else n}.lsr").write_text(prefix + text)
            env = {**os.environ, "LASER_CACHE": str(folder / "cache")}
            command = [sys.executable, "-B", str(TOOL), "build", f"{name}.lsr", "-o", "out.c"]
            results = []
            for _ in range(2):
                p = sp.run(command, cwd=folder, env=env, capture_output=True, text=True, timeout=45)
                assert p.returncode == want, (checked, p.returncode, p.stderr)
                lines = p.stderr.strip().splitlines()
                assert len(lines) == (errors if want else 0), (checked, lines)
                assert (folder / "out.c").exists() == (not want), (checked, p.stderr)
                for clue in clues:
                    assert clue in p.stderr, (checked, clue, p.stderr)
                for clue in absent:
                    assert clue not in p.stderr, (checked, clue, p.stderr)
                results.append((p.returncode, p.stdout, p.stderr))
            assert results[0] == results[1], (checked, results)
            checked += 1
            return folder, results[0]

        for prefix, name, shift in (("", "main", 0), ("// α\n\n", "renamed", 2)):
            build({"main": A, "helper": BODY}, 2,
                  (f"{name}.lsr:{8 + shift}:", f"item` comes from body at {name}.lsr:{6 + shift}",
                   f"body is declared at helper.lsr:{2 + shift}"), prefix, name)
            build({"main": A, "helper": BODY.replace("m.part(t, 0)", "t")}, 0, prefix=prefix, name=name)
            build({"main": B}, 2,
                  (f"{name}.lsr:{11 + shift}:", f"held by owner` at {name}.lsr:{5 + shift}", f"write at {name}.lsr:{7 + shift}"), prefix, name)
            build({"main": B.replace("m.put(owner, 0, 0)", "m.put(owner, 0, 0)\n\t\t\treturn 0")}, 0, prefix=prefix, name=name)
            dead = B.replace("m.put(owner, 0, 0)", "m.put(owner, 0, 0)\n\t\t\treturn 0").replace("let plain number = 1", "m.put(owner, 0, 0)")
            build({"main": dead}, 2, (f"{name}.lsr:{12 + shift}:",), prefix, name,
                  absent=("The earlier", f"write at {name}.lsr:{7 + shift}"))
            build({"main": B.replace("m.put(owner, 0, 0)", "m.put(m.made(), 2, 0)")}, 0, prefix=prefix, name=name)
            build({"main": C, "helper": INNER}, 2,
                  (f"{name}.lsr:{3 + shift}:", f"Needed at helper.lsr:{5 + shift}: inner needs key",
                   f"Needed at helper.lsr:{4 + shift}: given to part as r",
                   f"run may collect at helper.lsr:{3 + shift}"), prefix, name)
            build({"main": C.replace(": return m.middle(key)", ":\n\theld key\n\treturn m.middle(key)"), "helper": INNER}, 0, prefix=prefix, name=name)
            build({"main": D}, 2,
                  (f"{name}.lsr:{8 + shift}:", f"`n` of `Bound`, {name}.lsr:{2 + shift}", "of an earlier turn"), prefix, name)
            build({"main": D.replace("record Bound: n:", "record Bound: plain n:")}, 0, prefix=prefix, name=name)

        duplicate = INNER.replace("fn middle", "fn outside").replace("fn inner", "\n\nfn inner")
        build({"main": "use other\n" + C, "helper": INNER, "other": duplicate}, 2,
              ("Needed at helper.lsr:5: more than one declaration of inner",),
              absent=("Needed at other.lsr", "Needed at helper.lsr:4:"))
        build(E, 0)
        build({**E, "two": E["two"] + "pub fn go(x: u32) -> u32: return x\n"}, 2,
              ("main.lsr:3: go is already at two.lsr:3", "main.lsr:3: go is at two.lsr:3 too"), errors=2)

        # A real helper edit must change the warm diagnostic, then restoring it must restore the answer.
        folder, expected = build({"main": A, "helper": BODY}, 2, ("comes from body",))
        helper = folder / "helper.lsr"
        env = {**os.environ, "LASER_CACHE": str(folder / "cache")}
        command = [sys.executable, "-B", str(TOOL), "build", "main.lsr", "-o", "out.c"]
        for body, code in ((BODY.replace("m.part(t, 0)", "t"), 0), (BODY, 2)):
            helper.write_text(body)
            previous = (folder / "out.c").read_bytes() if (folder / "out.c").exists() else None
            p = sp.run(command, cwd=folder, env=env, capture_output=True, text=True, timeout=45)
            assert p.returncode == code, (code, p.stderr)
            if code:
                assert (p.returncode, p.stdout, p.stderr) == expected, p.stderr
                assert (folder / "out.c").read_bytes() == previous, "failed build changed the last published output"
            else:
                assert (folder / "out.c").exists(), p.stderr
        moved(folder)
    print(f"{checked} diagnostic cases and paired controls pass cold and warm; helper edit, moved declaration and reset agree")


if __name__ == "__main__":
    main()
