"""Pin the adapter contract independently of the patched Rust bodies.

For each declared call, track_caller identifies its source line at run
time. Only a successful return through the generated native binding
counts. Probe-only direct calls never satisfy a required site.
"""
from pathlib import Path
import os
import re

base = Path("integrated/game/core/src")
contract = Path(__file__).with_name("sites.tsv").read_text().splitlines()
contract += Path(__file__).with_name("shared.tsv").read_text().splitlines()
expected = {}
for row in contract:
    path, name, count = row.split()
    assert name not in expected and int(count) > 0
    expected[name] = (path, int(count))


def locate(sources, required=expected):
    found = {name: [] for name in expected}
    for path, text in sources.items():
        for kind in ("layer","snapshot","scene","directory","pending","reading"):
            for m in re.finditer(rf"(?<!\.)\b{kind}\s*\.(\w+)\(", text):
                name = kind + "_" + m[1]
                if name in expected:
                    assert expected[name][0] == path
                    found[name].append(text.count("\n", 0, m.start(1)) + 1)
        pattern = (r"\bk::(gc_tree_(?:tick|report))\(" if path == "hier.rs"
                   else r"crate::kv::(gc_\w+)\(")
        for match in re.finditer(pattern, text):
            name = match[1]
            line = text.count("\n", 0, match.start()) + 1
            if name not in expected or expected[name][0] != path or line in found[name]:
                raise ValueError(f"unregistered or ambiguous {path}:{line} {name}")
            found[name].append(line)
    for name in required:
        path, count = expected[name]
        if len(found[name]) != count:
            raise ValueError(f"{path} needs {count} {name} sites, found {len(found[name])}")
    return found


sources = {path: (base / path).read_text() for path, _ in expected.values()}
sites = locate(sources)
# Try building with the original Rust provider for each contracted entry.
# Check that entry in isolation so an earlier missing site cannot mask it.
# This stage runs before cargo. bypass.py also skips each entry individually
# in the compiled adapter, without checking any site counters on skip runs.
reference = Path(os.environ["RUST_TREE"]) / "game/core/src"
refused = []
for name, (path, count) in expected.items():
    try:
        locate({**sources, path: (reference / path).read_text()}, [name])
    except ValueError as error:
        if str(error) != f"{path} needs {count} {name} sites, found 0":
            raise
        refused.append(name)
    else:
        raise RuntimeError(f"accepted stock provider for {name}")
Path("stock-refusals").write_text("\n".join(refused)+"\n")

# Q1a and Q1b. An exact Rust fallback has the right value but loses
# a contracted site. Test the same admission gate before compiling.
seed = sources["view.rs"]
for dim, first, last in [("height", "top", "bottom"), ("width", "left", "right")]:
    call = f"crate::kv::gc_views_extent(s.{dim},i.{first},i.{last}).unwrap()"
    assert seed.count(call) == 1
    seed = seed.replace(call, f"(s.{dim} - i.{first} - i.{last}).max(0.0)")
    try:
        locate({**sources, "view.rs": seed})
    except ValueError as error:
        if "gc_views_extent" not in str(error):
            raise
        print("refused Rust fallback", error)
    else:
        raise RuntimeError(f"accepted Rust fallback for {dim}")

binding = Path("combined/combined.rs").read_text()
owners = {name: Path(f"{name}-abi/{name}.rs").read_text() for name in ("layer","snapshot","scene","directory","pending","reading")}
# A zero skip matches valid no-op paths in these four entries. Use a
# refusal, a forced reset or an impossible Tree request for those.
early = {
    "gc_views_recover": "true",
    "gc_views_advice": "8",
    "gc_tree_tick": "GcTreeRequest { op: u32::MAX, ..out_ret }",
    "gc_tree_report": "GcTreeRequest { op: u32::MAX, ..out_ret }",
}
# Bit 126 selects post-return corruption at the same contracted site.
# Preserve native edits, including cursor and owner session state.
substitutions = {
    "reading_start": "return Ok(3);",
    "reading_transfer": "return Ok(2);",
    "reading_publish": "arg_counts[0] ^= 1;",
    "reading_lookup": "arg_words[0] ^= 1;",
    "reading_notice": "arg_result[0] ^= 1;",
    "reading_finish": "return Ok(2);",
    **{n: "out_ret = !out_ret;" for n in sites if n.startswith(("gc_anchorkey_", "gc_rigslot_"))},
    "gc_rigslot_shot": "out_ret.ready = false;",
    "gc_pieces_begin": "out_ret.serial = 0;",
    "gc_pieces_write": "out_ret.serial = 0;",
    "gc_pieces_order": "out_ret.code = 0;",
    "gc_pieces_seal": "out_ret = !out_ret;",
    "gc_pieces_share": "out_ret = !out_ret;",
    "gc_tree_tick": "out_ret.op = u32::MAX;",
    "gc_tree_report": "out_ret.op = u32::MAX;",
    "gc_views_advice": "out_ret = 8;",
    "gc_views_extent": "out_ret = f32::NAN;",
    "gc_views_live_forget": "out_ret = !out_ret;",
    "gc_views_recover": "out_ret = !out_ret;",
    "gc_views_same_save": "out_ret = !out_ret;",
    "gc_views_scene": "out_ret = !out_ret;",
    "gc_views_readers": "out_ret = 0;",
    "gc_sim_presented": "out_ret = 0;",
    "layer_put": "arg_result[0] ^= 1;",
    "layer_finish": "arg_report[3] ^= 1;",
    "snapshot_acquire": "arg_projected[2] ^= 1;",
    **{n:"return Ok(2);" for n in ("snapshot_begin","snapshot_append","snapshot_seal","snapshot_close","snapshot_release")},
    "snapshot_read": "arg_header[0] ^= 1;",
    "snapshot_retire": "return Ok(2);",
    "layer_instance": "if !arg_canonical.is_empty() { arg_canonical[0] ^= 1; }",
    "layer_read": "arg_words[0] ^= 1;",
    "gc_owner_ordered_ordinal": "out_ret ^= 1;",
    "scene_resize": "arg_result[2] ^= 1;",
    "scene_present": "return Ok(3);",
    "directory_read": "arg_result[0] ^= 1;",
    "pending_push": "return Ok(2);",
    "pending_count": "return Ok(0);",
    "pending_transfer": "if !arg_dst.is_empty() { arg_dst[0] ^= 1; }",
    "directory_put": "return Ok(2);",
}
labels = []
repeated = 0
assert substitutions.keys() <= sites.keys()
for index, (name, lines) in enumerate(sites.items()):
    path = expected[name][0]
    arms = []
    individual = []
    for line in lines:
        arms.append(f"{line} => 1u128 << {len(labels)},")
        labels.append(f"{path}:{line} {name}")
        if len(lines)>1:
            individual.append(f"{line} => 1u128 << {len(sites)+repeated},")
            repeated+=1
    bad = substitutions.get(name, "out_ret = u32::MAX;")
    corrupt = f"if bit != 0 && crate::kv::replace_result(1u128 << {index}) {{ {bad} }}"
    owner, _, method = name.partition("_")
    if owner in owners:
        code = owners[owner]
        marker = f"pub fn r#{method}("
        assert code.count(marker) == 1
        code = code.replace(marker, "#[track_caller]\n    " + marker)
        start = code.index("status(unsafe" if method=="instance" else "let pair = unsafe", code.index(marker))
        end = code.index("?;",start) + 2
        assert end < code.index("\n    }",start)
        owners[owner] = code[:start] + f"""
        let caller = std::panic::Location::caller();
        let bit = if caller.file().ends_with("/{path}") {{
            match caller.line() {{ {' '.join(arms)} _ => 0u128 }}
        }} else {{ 0u128 }};
        if bit != 0 && crate::kv::bypass(1u128 << {index}) {{ return Ok(Default::default()); }}
        {code[start:end]}
        {corrupt}
        if crate::kv::recording() {{ crate::kv::observed({index}, bit); }}
""" + code[end:]
        continue
    marker = f"pub fn {name}("
    assert binding.count(marker) == 1
    binding = binding.replace(marker, "#[track_caller]\n" + marker)
    match = re.search(rf"^    let st = unsafe \{{ laser_{name}\(.*$", binding, re.M)
    assert match, name
    binding = binding[:match.start()] + f"""
    let caller = std::panic::Location::caller();
    let bit = if caller.file().ends_with("/{path}") {{
        match caller.line() {{ {' '.join(arms)} _ => 0u128 }}
    }} else {{ 0u128 }};
    let single = if bit==0 {{0}} else {{ match caller.line() {{ {' '.join(individual)} _ => 0u128 }} }};
    if bit != 0 && crate::kv::bypass((1u128 << {index}) | single) {{ return Ok({early.get(name,"out_ret")}); }}
{match[0]}
    {corrupt}
    if st == 0 && crate::kv::recording() {{ crate::kv::observed({index}, bit); }}
""" + binding[match.end():]
for name, code in owners.items():
    Path(name+"-tracked.rs").write_text(code)
assert 0 < len(sites) <= len(labels) <= 127
# Each repeated ordinary entry has a second set of skip bits.
assert len(sites)+repeated <= 126
Path("tracked.rs").write_text(binding)
Path("entry-names").write_text("\n".join(sites)+"\n")
Path("call-sites").write_text("\n".join(labels)+"\n")
