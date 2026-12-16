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
expected = {}
for row in contract:
    path, name, count = row.split()
    assert name not in expected and int(count) > 0
    expected[name] = (path, int(count))


def locate(sources, required=expected):
    found = {name: [] for name in expected}
    for path, text in sources.items():
        for kind in ("layer","snapshot","scene"):
            for m in re.finditer(rf"\b{kind}\.(\w+)\(", text):
                name = kind + "_" + m[1]
                if name in expected:
                    assert expected[name][0] == path
                    found[name].append(text.count("\n", 0, m.start()) + 1)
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
owners = {name: Path(f"{name}-abi/{name}.rs").read_text() for name in ("layer","snapshot","scene")}
# High bits corrupt a result only after the actual operation has run.
substitutions = {
    "layer_put": "arg_result[0] ^= 1;",
    "layer_finish": "arg_report[3] ^= 1;",
    "snapshot_acquire": "arg_projected[0] ^= 1;",
    "snapshot_retire": "return Ok(2);",
    "layer_instance": "if !arg_canonical.is_empty() { arg_canonical[0] ^= 1; }",
    "layer_read": "arg_words[0] ^= 1;",
    "gc_owner_ordered_ordinal": "out_ret ^= 1;",
    "scene_resize": "arg_result[2] ^= 1;",
    "scene_present": "return Ok(3);",
}
labels = []
repeated = 0
assert len(substitutions) <= 15
for index, (name, lines) in enumerate(sites.items()):
    path = expected[name][0]
    arms = []
    individual = []
    for line in lines:
        arms.append(f"{line} => 1u64 << {len(labels)},")
        labels.append(f"{path}:{line} {name}")
        if len(lines)>1:
            individual.append(f"{line} => 1u64 << {len(sites)+repeated},")
            repeated+=1
    corrupt = ""
    if name in substitutions:
        corrupt = f"if crate::kv::bypass(1u64 << {48+list(substitutions).index(name)}) {{ {substitutions[name]} }}"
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
            match caller.line() {{ {' '.join(arms)} _ => 0u64 }}
        }} else {{ 0u64 }};
        if crate::kv::bypass(1u64 << {index}) {{ return Ok(Default::default()); }}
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
        match caller.line() {{ {' '.join(arms)} _ => 0u64 }}
    }} else {{ 0u64 }};
    let single = if bit==0 {{0}} else {{ match caller.line() {{ {' '.join(individual)} _ => 0u64 }} }};
    if crate::kv::bypass((1u64 << {index}) | single) {{ return Ok(out_ret); }}
{match[0]}
    {corrupt}
    if st == 0 && crate::kv::recording() {{ crate::kv::observed({index}, bit); }}
""" + binding[match.end():]
for name, code in owners.items():
    Path(name+"-tracked.rs").write_text(code)
assert 0 < len(sites) <= len(labels) <= 63
# Each repeated ordinary entry has a second set of skip bits.
assert len(sites)+repeated <= 48
Path("tracked.rs").write_text(binding)
Path("entry-names").write_text("\n".join(sites)+"\n")
Path("call-sites").write_text("\n".join(labels)+"\n")
