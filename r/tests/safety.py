"""Local partial correctness, unchanged total answers and realistic negative controls."""
import contextlib
import io
import os
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import laser
import safety
import stops
from generic import Given
from laws import look_at_all
from program import all_called
from syntax import Wrong


def run(folder, *args):
    return sp.run([sys.executable, "-B", HERE.parent / "laser.py", *map(str, args)],
                  capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(folder)})


def proofs(folder):
    return {p.name: p.read_bytes() for p in Path(folder).glob("*.proof")}


def total_lines(text):
    return [re.sub(r" \([0-9.]+ s(?:, .*known from before)?\)$", "", line)
            for line in text.splitlines() if "known from before" not in line and " s)" not in line]



def callback_boundaries(temporary):
    """No solver: function parameters specialize before runtime proof bodies exist."""
    template = "fn param_fact(f: fn() -> bool):\n\tneeds f()\n\tassert false\n"
    bare = Path(temporary, "bare.lsr")
    bare.write_text(template)
    source = laser.program(bare)
    look_at_all(source)
    laser.check(source)
    assert source.decls["param_fact"][0] == "anyfn"
    assert "param_fact" not in {d[2] for d in source.fns("fn", "pub")}
    with patch.object(laser, "CBMC", Path("not-executed")), patch.object(safety, "query", side_effect=AssertionError("an uninstantiated callback reached the solver")):
        try:
            safety.report(laser, bare, ["param_fact"], [], 1)
            raise AssertionError("an uninstantiated callback became a runtime proof target")
        except laser.Mistakes as error:
            assert "there is no function param_fact" in str(error), str(error)
    path = Path(temporary, "callbacks.lsr")
    prefix = "fn diverges() -> bool:\n\tgives not result\n\twhile true: pass\n\treturn false\nfn finite() -> bool: return true\n"
    program = prefix + template + "fn indirect(f: fn() -> bool): param_fact(f)\nfn instantiated(): param_fact(diverges)\nfn transitive(): indirect(diverges)\nfn finite_callback(): param_fact(finite)\n"
    path.write_text(program)
    model = safety.Model(path)
    specialized = model.decls["param_fact__diverges"]
    assert not specialized[3] and not model.params(specialized)
    targets, _ = all_called(specialized[5][0][2])
    assert targets and all(isinstance(n, Given) and n in model.decls for n in targets), targets
    for name in ("param_fact__diverges", "instantiated", "transitive"):
        model = safety.Model(path)
        try:
            stops.question(model, model.decls[name])
            raise AssertionError(f"{name}: partial callback escaped the logical-call restriction")
        except Wrong as error:
            assert "erased fact calling diverges" in error.what, error.what
    model = safety.Model(path)
    assert stops.question(model, model.decls["finite_callback"])
    invalid = {
        "local": ("fn trial():\n\tlet f = diverges\n\tassert f()\n", "there is no diverges here"),
        "typed_local": ("fn trial():\n\tlet f: fn() -> bool = diverges\n\tassert f()\n", "a function is filled in where another one is called"),
        "returned": ("fn maker() -> fn() -> bool: return diverges\nfn trial(): assert maker()()\n", "a function is filled in where another one is called"),
        "record": ("record Closure: f: fn() -> bool\nfn trial(c: Closure): assert c.f()\n", "a function is filled in where another one is called"),
    }
    for name, (tail, reason) in invalid.items():
        path = Path(temporary, name + ".lsr")
        path.write_text(prefix + tail)
        try:
            source = laser.program(path)
            look_at_all(source)
            laser.check(source)
            raise AssertionError(f"{name}: runtime function values were admitted; audit safety before enabling them")
        except laser.Mistakes as error:
            assert reason in str(error), str(error)
    print("Callback boundaries: uninstantiated targets rejected; specialized partial callbacks rejected; finite callback body accepted.")
    print("Local, returned and record-stored runtime function values rejected by the ordinary front end; no solver run.")


def main():
    assert laser.CBMC, "CBMC is required"
    path = HERE / "safety.lsr"
    with tempfile.TemporaryDirectory(prefix="laser-safety-") as temporary:
        cache = Path(temporary, "cache")
        os.environ["LASER_CACHE"] = str(cache)
        laser.begin()
        callback_boundaries(temporary)
        before = run(cache, "stops", path, "--seconds", "3")
        assert before.returncode == 1, before.stdout + before.stderr
        total = stops.Model(path)
        original = stops.question(total, total.decls["repeating"])
        disk = proofs(cache)
        assert disk, "the total mode must have populated its proof cache"
        done = run(cache, "safety", path, "--seconds", "3")
        assert done.returncode == 1, done.stdout + done.stderr
        good = {"dispatch", "repeating", "wrapping_sum", "exits", "maybe", "conditional_caller", "unreachable", "contradictory", "opaque", "modular", "scalar_shadow", "step"}
        bad = {"late_failure": "the assert is false", "bad_invariant": "this is not kept", "entry_invariant": "this is not kept",
               "bad_nonprogress": "there is no such element", "condition_continue": "there is no such element",
               "checked_sum": "the result does not fit", "wrong_post": "this is not what it gives",
               "recursion": "within 1000 calls", "opaque_bad": "the assert is false", "allocation": "allocation can fail"}
        for name in good:
            assert f" {name}: local safety obligations closed" in done.stdout, done.stdout + done.stderr
        for name, reason in bad.items():
            section = done.stdout.split(f" {name}: open or unknown", 1)
            assert len(section) == 2, done.stdout + done.stderr
            detail = section[1].split("\nsafety.lsr:", 1)[0]
            assert reason in detail and "no answer" not in detail and "cannot be asked" not in detail, (name, detail)
            if name == "bad_invariant":
                line = path.read_text().splitlines().index("\t\tkeep n < 4") + 1
                assert f"safety.lsr:{line}: this is not kept" in detail, detail
        assert "Reachability unknown" in done.stdout and "no executed entry" in done.stdout
        assert "foreign implementations" in done.stdout and "not a whole-program" in done.stdout
        assert proofs(cache) == disk, "safety changed total proof-cache entries"
        after = run(cache, "stops", path, "--seconds", "3")
        assert after.returncode == before.returncode and total_lines(after.stdout) == total_lines(before.stdout), (before.stdout, after.stdout)
        again = stops.Model(path)
        assert stops.question(again, again.decls["repeating"]) == original
        partial = safety.Model(path)
        question = stops.question(partial, partial.decls["repeating"])
        assert '"ends AT(' in original and '"ends AT(' not in question
        full = stops.Model(path)
        assert "phase" in stops.question(full, full.decls["modular"])
        assert "phase" not in stops.question(partial, partial.decls["modular"])
        selected = run(cache, "safety", path, "dispatch", "--seconds", "3")
        assert selected.returncode == 0 and "1 of 1 local safety" in selected.stdout, selected.stdout + selected.stderr
        witness = run(cache, "ask", path, "finite_execution", "--seconds", "0.1")
        assert witness.returncode == 0 and "finite_execution:" in witness.stdout, witness.stdout + witness.stderr
        # A model-level unknown must never produce a closed partial verdict.
        with patch.object(safety, "query", lambda *args: ("the prover gave up", False)), contextlib.redirect_stdout(io.StringIO()) as out:
            result = safety.report(laser, path, ["repeating"], [], 1)
        assert result == 1 and "open or unknown" in out.getvalue(), out.getvalue()
        for failure in (None, "the prover gave up"):
            with patch.object(safety, "query", lambda *args: (failure, False)), contextlib.redirect_stdout(io.StringIO()) as out:
                assert safety.report(laser, path, ["repeating"], [], 1) == 1
            assert "open or unknown" in out.getvalue(), out.getvalue()
        with patch.object(stops.Model, "lost", lambda self, d: {(1 << 24) | d[1]}), contextlib.redirect_stdout(io.StringIO()) as out:
            assert safety.report(laser, path, ["repeating"], [], 1) == 1
        assert "lost this check" in out.getvalue(), out.getvalue()
        with patch.object(laser, "CBMC", None):
            try:
                safety.report(laser, path, [], [], 1)
                raise AssertionError("a missing solver was accepted")
            except laser.Mistakes:
                pass
        first_cache = Path(temporary, "partial-first")
        first = run(first_cache, "safety", path, "dispatch", "--seconds", "3")
        assert first.returncode == 0 and not proofs(first_cache), first.stdout + first.stderr
        later = run(first_cache, "stops", path, "--seconds", "3")
        assert later.returncode == before.returncode and total_lines(later.stdout) == total_lines(before.stdout), (before.stdout, later.stdout)
        stack = Path(temporary, "stack.lsr")
        stack.write_text("pub fn wide(i: u32, x: u8) -> u8:\n\tvar a: u8[600000] = unset\n\ta[i % 600000] = x\n\treturn a[x]\n")
        wide = run(cache, "safety", stack, "wide", "--seconds", "3")
        assert wide.returncode == 1 and "measured stack exceeds" in wide.stdout, wide.stdout + wide.stderr
        for failure in (None, "the prover gave up"):
            with patch.object(safety, "query", lambda *args: (failure, False)), patch.object(laser, "room", lambda path: lambda _: {"repeating": stops.THREAD + 1}), patch.object(stops, "PATIENT", -1), contextlib.redirect_stdout(io.StringIO()) as out, contextlib.redirect_stderr(io.StringIO()) as progress:
                assert safety.report(laser, path, ["repeating"], [], 1) == 1
            assert "measured stack exceeds" in out.getvalue() and "open or unknown" in out.getvalue(), out.getvalue()
            assert "have an answer" in progress.getvalue() and "known is kept" not in progress.getvalue(), progress.getvalue()
        # Erased facts cannot gain false logical values from a partial helper, directly or indirectly.
        ghost = Path(temporary, "ghost.lsr")
        ghost.write_text("fn partial() -> bool:\n\tgives not result\n\twhile true: pass\n\treturn false\nfn indirect() -> bool: return partial()\nfn apply(f: fn() -> bool) -> bool: return f()\nfn higher_fact():\n\tneeds apply(partial)\n\tassert false\nfn direct_fact():\n\tneeds partial()\n\tassert false\nfn indirect_fact():\n\tneeds indirect()\n\tassert false\n")
        for name in ("direct_fact", "indirect_fact", "higher_fact"):
            got = run(cache, "safety", ghost, name, "--seconds", "2")
            assert got.returncode != 0 and "erased fact calling" in got.stdout + got.stderr, got.stdout + got.stderr
        contradiction = Path(temporary, "contradiction.lsr")
        contradiction.write_text("fn impossible(n: u32):\n\tneeds n == 0 and n == 1\n\treturn\n")
        got = run(cache, "safety", contradiction, "--seconds", "2")
        assert got.returncode == 2 and "always false" in got.stderr, got.stdout + got.stderr
        for args in (("safety", path, "missing"), ("safety", path, "finite_execution"), ("safety", path, "--prove", "4"), ("safety", path, "--seconds", "0"), ("safety", path, "--explain", "dispatch"), ("check", path, "--explain", "dispatch")):
            got = run(cache, *args)
            assert got.returncode != 0, (args, got.stdout, got.stderr)
        print(done.stdout)
        print("Finite native dispatch witness passed; it does not witness arbitrary or infinite inputs.")
        print("Total answers and generated total question unchanged; safety wrote no total proof entries.")
        print("Erased partial logical calls, detectable contradictions and solver errors fail closed.")


if __name__ == "__main__":
    if sys.argv[1:] == ["--callbacks"]:
        with tempfile.TemporaryDirectory(prefix="laser-callbacks-") as temporary:
            os.environ["LASER_CACHE"] = str(Path(temporary, "cache"))
            laser.begin()
            callback_boundaries(temporary)
    else:
        main()
