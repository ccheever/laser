"""Prove both call and result dependence, including a discarded Debug call."""
from pathlib import Path
import os
import re
import shutil
import subprocess

d = Path(os.environ["d"])
out = d / "observer"
out.mkdir(exist_ok=True)
adapter = d / "integrated/num/src"
lib = (adapter/"lib.rs").read_text()


def entries():
    """Expand the public functions, formatters, macros and Piece types."""
    names = set(re.findall(r"pub fn (\w+)\(", lib + (adapter/"js.rs").read_text()))
    names.update(re.findall(r"#\[macro_export\]\s*macro_rules! (\w+)", lib))
    for trait, typ in re.findall(r"impl fmt::(\w+) for (\w+) \{", lib):
        names.add(f"{trait}.{typ}")
    for kind, typ in re.findall(r"^(display|wrapper)!\((\w+),", lib, re.M):
        names.add(f"Debug.{typ}")
        if kind == "display":
            names.add(f"Display.{typ}")
    for typ in re.findall(r"^impl.*? Piece for ([^ ]+) \{", lib, re.M):
        names.add("Piece."+{"&T": "ref", "std::rc::Rc<str>": "Rc"}.get(typ, typ))
    for types in re.findall(r"^integer!\(\d+, ([^)]+)\)", lib, re.M):
        names.update("Piece."+t for t in types.split(", "))
    names.update("Piece."+t for t in re.findall(r"^scalar!\(\d+, (\w+),", lib, re.M))
    return names


def instrument(match):
    # Perturb only the result selected by the probe, after a successful call.
    name = match[1]
    if name in ("num_format", "num_debug", "num_error", "num_js", "num_push_js", "num_piece"):
        action = '''if out_ret.status == 0 { dst[0] = b'!'; out_ret.end = 1; }'''
    elif name in ("num_parse_f32", "num_parse_f64", "num_css_f32", "num_css_f64", "num_css_percent"):
        action = "out_ret.status = 0; out_ret.bits ^= 1;"
    else:
        action = {"num_is_css_number": "out_ret = !out_ret;",
                  "num_civil": "out_ret.day ^= 1;",
                  "num_roundtrip_basis_points": "out_ret.present = !out_ret.present;",
                  "num_plan": "out_ret.end = 0;"}.get(name)
    if action is None:
        return match[0]
    return match[0] + f'\n    if crate::note("{name}") {{ {action} }}'


bindings = (d/"num.rs").read_text()
src = re.sub(r"^ +let st = unsafe \{ laser_(num_\w+)\(.*\) \};\n +LaserError::from_status\(st\)\?;",
             instrument, bindings, flags=re.M)
(out/"num.rs").write_text(src + """
thread_local! {
    static PROBE: std::cell::Cell<(&'static str, bool, bool)> = const { std::cell::Cell::new(("", false, false)) };
}
pub fn begin(name: &'static str, perturb: bool) { PROBE.with(|p| p.set((name, perturb, false))); }
pub fn hit() -> bool { PROBE.with(|p| p.get().2) }
fn note(name: &'static str) -> bool {
    PROBE.with(|p| {
        let (wanted, perturb, _) = p.get();
        if name != wanted { return false; }
        p.set((wanted, perturb, true));
        perturb
    })
}
""")


def build(*args, bypass=""):
    env = os.environ.copy()
    env.pop("NUM_BYPASS", None)
    if bypass:
        env["NUM_BYPASS"] = bypass
    subprocess.run(["rustc", "-Cpanic=abort", "--out-dir", out, *args], env=env, check=True)


build("--edition=2024", "-O", "--crate-name=num_k", "--crate-type=rlib", out/"num.rs",
      f"-Lnative={d}", "-lstatic=number")
deps = ["--edition=2021", f"-Ldependency={out}", "--extern", f"num_k={out}/libnum_k.rlib"]
build(*deps, "--crate-name=observed", "--crate-type=rlib", adapter/"lib.rs")
# The per-entry controls use the same source as Cargo, compiled once without
# linker-plugin LTO so each tiny control executable can link independently.
build("--edition=2021", "-O", "--crate-name=stock_num", "--crate-type=rlib",
      Path(os.environ["RUST_TREE"])/"num/src/lib.rs")
pin = out/"libstock_num.rlib"
observed = out/"libobserved.rlib"
catalog = entries()


def run(lib, code, discard="", bypass=""):
    build(*deps, "--extern", f"subject={lib}", "--extern", f"pin={pin}",
          "oracle/calls.rs", bypass=bypass)
    result = subprocess.run([out/"calls"], text=True, capture_output=True)
    assert result.returncode == code, (discard, result)
    actual = set(re.findall(r"^entry (.+)$", result.stdout, re.M))
    assert actual == catalog, (actual-catalog, catalog-actual)
    n, missed, unchanged = map(int, re.search(
        r"probes=(\d+) missed=(\d+) unchanged=(\d+)", result.stdout).groups())
    assert n > 0 and missed == (n if code == 3 else 0), result
    if code == 4:
        errors = result.stderr.splitlines()
        assert unchanged == len(errors) > 0 and set(errors) == {"discard "+discard}, result
    else:
        assert unchanged == missed, result
    return n


n = run(observed, 0)
assert run(pin, 3) == n
# Reproduce the actual auditor's adapter fault, including the native call.
before = "debug_fields(f, self.0.to_bits(), 3, self.1 as u64)"
assert lib.count(before) == 1
after = """let _ = k::num_debug(&mut [0; 64], self.0.to_bits(), 3, self.1 as u64, 0, 0, u32::MAX, 1, 32).unwrap();
        f.debug_tuple("Fixed").field(&self.0).field(&self.1).finish()"""
for file in ["js.rs", "names.rs"]:
    shutil.copyfile(adapter/file, out/file)
(out/"discard.rs").write_text(lib.replace(before, after))
build(*deps, "--crate-name=discard", "--crate-type=rlib", out/"discard.rs")
assert run(out/"libdiscard.rlib", 4, "Debug.Fixed") == n
for name in sorted(catalog):
    assert run(observed, 4, name, name) == n
    print("refused", name, flush=True)
print(f"probes={n} calls={n} results={n} entries={len(catalog)} fixed_discard=1")
