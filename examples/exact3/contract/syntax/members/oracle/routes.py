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

def scalar(fields):
    return next((i for i, (_, ty) in enumerate(fields)
                 if ty in ("usize", "u32", "u16", "i32", "bool", "f64")), None)

def changes():
    from schema import definitions
    arms = []
    for t, _, variants in definitions():
        for tag, (_, _, fields) in enumerate(variants):
            i = scalar(fields)
            # With only opaque handles, the adapter must refuse substitution.
            # A unit has no cells and must validate the row header instead.
            action = f"cells[{i or 0}] ^= 1" if fields else "rows[1] ^= 1"
            arms.append(f"({t},{tag}) => {action},")
    effects = {
        "cs_member_put": "match (type_id, variant) {" + "".join(arms) + "_ => unreachable!()}",
        "cs_mem_window": "out_ret ^= 1;",
        "cs_argument_overflows": "out_ret = !out_ret;",
        "cs_failure_fragment": 'crate::replace_text(dst,&mut out_ret,b"!",b"?");',
        "cs_is_method": "out_ret = !out_ret;",
        "cs_anatomy_is_empty": "out_ret = !out_ret;",
        "cs_step_kind": 'crate::replace_text(dst,&mut out_ret,b"Tap",b"Drag");',
        "cs_failure_word": ('if call { crate::replace_text(dst,&mut out_ret,b"unknown-source",b"unavailable"); } '
                            'else { crate::replace_text(dst,&mut out_ret,b"timeout",b"refused"); }'),
        "cs_consequence_word": 'crate::replace_text(dst,&mut out_ret,b"reads",b"writes");',
        "cs_failure_named": "out_ret = u32::from(out_ret == 0);",
        "cs_param_attr": "out_ret = if out_ret == u32::MAX {0} else {u32::MAX};",
        "cs_sequence_option": "out_ret = if out_ret == u32::MAX {0} else {u32::MAX};",
        "cs_splice_after": "at[0] ^= 1;",
        "cs_splice": "dst.swap(0, 1);",
        "cs_members_declared": "dst[1] ^= 1;",
        "cs_take_marks": "marks[3] ^= 1; keep[0] ^= 1;",
    }
    for entry in ("argument", "method_fix", "method_form", "refusal", "param_text",
                  "anatomy_declared", "anatomy_written", "tool_derive", "failure_line"):
        effects["cs_" + entry] = 'crate::replace_text(dst,&mut out_ret,b"!",b"?");'
    assert effects.keys() == entries
    return effects

def bind():
    # This is the generated Rust wrapper for the *test* library. Count only
    # after status validation, never on entry into a Rust implementation.
    source = Path("abi/joined.rs").read_text()
    effects = changes()
    for entry in sorted(entries):
        start = source.index("pub fn " + entry + "(")
        end = source.index("\n}", start)
        block = source[start:end]
        status = "LaserError::from_status(st)?;"
        assert block.count(status) == 1 and "laser_" + entry + "(" in block, entry
        key = entry + ("/" + detail[entry] if entry in detail else "")
        observed = 'if crate::observe(|| format!("' + key + '")) { ' + effects[entry] + ' }'
        source = source[:start] + block.replace(status, status + "\n    " + observed) + source[end:]
    source += Path(__file__).with_name("challenge.rs").read_text()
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
    counts = dict(line.split("\t") for line in Path("adapted.routes.flow").read_text().splitlines())
    assert not Path("stock.routes.flow").read_bytes()
    assert counts.keys() == expected, counts.keys() ^ expected
    assert all(int(n) > 0 for n in counts.values())
    print(sum(map(int, counts.values())), "result probes across", len(counts), "routes")
    print(len(entries), "ABI entries,", len(expected), "runtime routes verified and Rust fallbacks rejected")

if __name__ == "__main__":
    {"bind": bind, "verify": verify}[sys.argv[1]]()
