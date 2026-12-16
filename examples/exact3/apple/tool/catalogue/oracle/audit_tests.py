"""Compile the pinned build-script policy and use its outputs as replay vectors."""
import json
import os
from pathlib import Path
import subprocess

from recipe_tests import literal

here = Path(__file__).resolve().parent
vectors = here / "audit_vectors.jsonl"


def inputs():
    one = "cargo:rerun-if-env-changed="
    two = "cargo::rerun-if-env-changed="
    for line in ["", "\n", "\r\n", "cargo:rerun-if-changed=x", one[:-1], two[:-1], one, two,
                 one + "LIBC_BUILD_VERBOSE\n" + two + "RUSTC_BOOTSTRAP\n",
                 one + "UNDECLARED_INPUT\n", "xyz\n" + two + "MISSING\n" + one + "later",
                 "\n\n" + one + "ICU4X_DATA_DIR\r\n" + two + "RUST_LIBC_UNSTABLE_FREEBSD_VERSION",
                 two + "RUSTC_BOOTSTRAP\r", one + "RUSTC_BOOTSTRAP\r\n",
                 one + " RUSTC_BOOTSTRAP\n", two + "部署\r\n", " " + one + "BAD",
                 one + "A", two + "invalid=1", one + "AB\n\n", "\r" + two + "x",
                 "\n" + one + "LIBC_BUILD_VERBOSE\n" + two + "BAD\r\n"]:
        yield line


def harvest(work):
    rust = Path(os.environ["RUST_TREE"]) / "apple/tool/src/build"
    def body(file, name):
        src = (rust / file).read_text()
        a = src.index("pub(super) fn " + name + "(")
        return src[a:src.index("\n}", a) + 2]
    source = """type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
mod recipe {
""" + body("catalogue_recipe.rs", "declared_build_environment") + """
mod audit {
    use super::super::Result;
""" + body("catalogue_audit.rs", "check_build_environment") + """
}
pub(super) fn check(data: &str) -> super::Result<()> { audit::check_build_environment(data) }
}
fn main() {
    let data = std::env::args().nth(1).unwrap();
    if let Err(e) = recipe::check(&data) { print!("{e}"); }
}
"""
    (work/"audit_reference.rs").write_text(source)
    subprocess.run(["rustc", "--edition=2021", "audit_reference.rs", "-o", "audit_reference"],
                   cwd=work, check=True)
    lines = []
    for value in inputs():
        result = subprocess.check_output([work/"audit_reference", value]).decode()
        lines.append(json.dumps([value, result], ensure_ascii=False))
    return "\n".join(lines) + "\n"


def cases():
    for i, line in enumerate(vectors.read_text().splitlines()):
        data, expected = json.loads(line)
        size = len(expected.encode())
        call = f"at_audit_environment(data: {literal(data.encode())}, edit dst: dst.as_mut_slice().take_mut("
        body = [f"pub fn test_at_audit_environment_{i}() -> bool:", "\tfacets fuel",
                f"\tvar dst: FixedArray[u8,{size+1}]=fixed_new()", "\tdst[0]=95"]
        if size:
            body += [f"\tif {call}{size-1})) != -{size} or dst[0]!=95: return false"]
        body += [f"\tdst[{size}]=17", f"\tif {call}{size}))!={size} or dst[{size}]!=17: return false",
                 f"\treturn dst.as_slice().eq_at(0,{literal(expected.encode())})\n"]
        yield "\n".join(body)
