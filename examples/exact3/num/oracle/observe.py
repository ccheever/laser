"""Detect a skipped native call even if a Rust replacement gives the right answer."""
import os
from pathlib import Path
import re
import subprocess

d = Path(os.environ["d"])
out = d / "observer"
out.mkdir(exist_ok=True)
pin = d / "stock-target/release/libexact_num.rlib"
src = (d / "num.rs").read_text()
# Instrument a private copy of the generated binding after each C call.
src, changed = re.subn(r"^( +let st = unsafe \{ laser_(num_\w+)\(.*\) \};)$",
                       r'\1\n    crate::note("\2");', src, flags=re.M)
assert changed and changed == src.count("let st = unsafe { laser_num_")
(out / "num.rs").write_text(src + """
thread_local! {
    static CALLS: std::cell::RefCell<Vec<&'static str>> = Default::default();
}
fn note(name: &'static str) { CALLS.with(|calls| calls.borrow_mut().push(name)); }
pub fn take() -> Vec<&'static str> { CALLS.with(|calls| calls.take()) }
""")

def compile_rust(*args):
    subprocess.run(["rustc", "-O", "-Cpanic=abort", "--out-dir", out, *args], check=True)

bindings = out / "libnum_k.rlib"
compile_rust("--edition=2024", "--crate-name=num_k", "--crate-type=rlib", out / "num.rs",
             f"-Lnative={d}", "-lstatic=number")
deps = ["--edition=2021", f"-Ldependency={out}", "--extern", f"num_k={bindings}"]
compile_rust(*deps, "--crate-name=observed", "--crate-type=rlib", d / "integrated/num/src/lib.rs")
for lib, code in [(out / "libobserved.rlib", 0), (pin, 3)]:
    compile_rust(*deps, "-Clto=thin", "-Ccodegen-units=1", "--extern", f"subject={lib}", "--extern", f"pin={pin}", "oracle/calls.rs")
    result = subprocess.run([out / "calls"], text=True, capture_output=True)
    assert result.returncode == code, result
    n, missed = map(int, re.fullmatch(r"probes=(\d+) missed=(\d+)\n", result.stdout).groups())
    assert n > 0 and missed == (n if code else 0), result
    print("stock" if code else "adapter", result.stdout.strip())
