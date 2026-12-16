"""Check the pinned ColdContext return type on the generated jobs adapter."""
from pathlib import Path
import sys

API = Path(__file__).resolve().parents[2]


def change(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)


def install(src, stock):
    """Keep the K index. Only the borrowed Rust view needs a BTreeSet."""
    cold = src / "job/cold.rs"
    signature = "Option<&alloc::collections::BTreeSet<usize>>"
    original = (stock / "job/cold.rs").read_text()
    start = original.index("pub fn bookmark_overlays(")
    declaration = original[start:original.index("{", start)]
    assert signature in declaration
    body = cold.read_text()
    if declaration in body:
        return
    body = change(body, declaration.replace(signature, "Option<&[usize]>"), declaration)
    children = src / "incremental/children.rs"
    text = children.read_text()
    text = change(text, "OnceCell<Vec<usize>>", "OnceCell<alloc::collections::BTreeSet<usize>>")
    text = change(text, "fn ordered(&self) -> &[usize]", "fn ordered(&self) -> &alloc::collections::BTreeSet<usize>")
    # Reject repeats and out-of-order results before collect can conceal them.
    text = change(text, "result.into_iter().map(|n|usize::try_from(n).unwrap()).collect()",
                  """assert!(result.windows(2).all(|pair|pair[0]<pair[1]));
            result.into_iter().map(|n|usize::try_from(n).unwrap()).collect()""")
    text = change(text, """core::slice::Iter<'_,usize> {
        let v=self.ordered();
        v[v.partition_point(|x|*x<range.start)..v.partition_point(|x|*x<range.end)].iter()""",
                  """alloc::collections::btree_set::Range<'_,usize> {
        self.ordered().range(range)""")
    cold.write_text(body)
    children.write_text(text)


def main():
    # Run jobs/check.sh build first for the native ABI and generated bindings.
    sys.path.insert(0, str(API / "jobs/oracle/adapter"))
    from integrate import RUST, prepare, probes
    work, env = prepare()
    install(work / "layout/api/src", RUST / "layout/api/src")
    control, adapter = probes(work, env)
    assert {"la_jobs_overlay_put", "la_jobs_overlay_view", "la_jobs_bookmark"} <= set(adapter["runtime_calls"])
    print("ColdContext bookmark probes", control["passed"], adapter["passed"])


if __name__ == "__main__":
    main()
