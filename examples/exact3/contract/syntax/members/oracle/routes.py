"""Observe successful native ABI calls independently of the Rust adapter."""
from pathlib import Path
import re
import sys

src = Path(__file__).resolve().parents[1]
# K exports called from the Rust public API. Constants alone use no runtime route.
entries = set()
for name in (src / "sources.txt").read_text().splitlines():
    entries.update(re.findall(r"^pub fn (cs_\w+)\(", (src / name).read_text(), re.M))
entries.remove("cs_member_constant")
detail = {
    "cs_failure_named": "{call}",
    "cs_failure_word": "{call}",
    "cs_step_kind": "{tag}",
    "cs_member_put": "{type_id}/{variant}",
}

def bind():
    # This is the generated Rust wrapper for the *test* library. Count only
    # after status validation, never on entry into a Rust implementation.
    source = Path("abi/joined.rs").read_text()
    for entry in sorted(entries):
        start = source.index("pub fn " + entry + "(")
        end = source.index("\n}", start)
        block = source[start:end]
        status = "LaserError::from_status(st)?;"
        assert block.count(status) == 1 and "laser_" + entry + "(" in block, entry
        key = entry + ("/" + detail[entry] if entry in detail else "")
        observed = 'crate::observe(|| format!("' + key + '"));'
        source = source[:start] + block.replace(status, status + "\n    " + observed) + source[end:]
    source += r'''
std::thread_local! {
    static ROUTES: std::cell::RefCell<Option<std::collections::BTreeSet<String>>> =
        const { std::cell::RefCell::new(None) };
}
fn observe(key: impl FnOnce() -> String) {
    ROUTES.with(|routes| {
        if let Some(set) = routes.borrow_mut().as_mut() { set.insert(key()); }
    });
}
pub fn begin_trace() {
    ROUTES.with(|routes| *routes.borrow_mut() = Some(Default::default()));
}
pub fn end_trace() -> Vec<String> {
    ROUTES.with(|routes| routes.borrow_mut().take().unwrap().into_iter().collect())
}
'''
    Path("abi/observed.rs").write_text(source)

def required():
    from schema import definitions
    keys = entries - detail.keys()
    for entry in ("cs_failure_named", "cs_failure_word"):
        keys.update(entry + "/" + b for b in ("true", "false"))
    for t, name, variants in definitions():
        for tag in range(len(variants)):
            keys.add(f"cs_member_put/{t}/{tag}")
            if name == "Step":
                keys.add(f"cs_step_kind/{tag}")
    return keys

def verify():
    expected = required()
    def missing(path):
        return expected - set(Path(path).read_text().splitlines())
    # Same driver and same answer bytes, with the unmodified Rust crate
    # providing every body. Each individual requirement must reject it.
    assert Path("answers.tsv").read_bytes() == Path("adapted.tsv").read_bytes()
    assert missing("stock.routes") == expected, "Rust control entered K"
    absent = missing("adapted.routes")
    if absent:
        sys.exit("missing successful K calls: " + ", ".join(sorted(absent)))
    print(len(entries), "ABI entries,", len(expected), "runtime routes verified and Rust fallbacks rejected")

if __name__ == "__main__":
    {"bind": bind, "verify": verify}[sys.argv[1]]()
