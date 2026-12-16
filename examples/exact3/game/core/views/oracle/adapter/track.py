"""Pin the adapter contract independently of the patched Rust bodies.

For each declared call, track_caller identifies its source line at run
time. Only a successful return through the generated native binding
counts. Probe-only direct calls never satisfy a required site.
"""
from pathlib import Path
import re

base = Path("integrated/game/core/src")
contract = Path(__file__).with_name("sites.tsv").read_text().splitlines()
expected = {}
for row in contract:
    path, name, count = row.split()
    assert name not in expected and int(count) > 0
    expected[name] = (path, int(count))


def locate(sources):
    found = {name: [] for name in expected}
    for path, text in sources.items():
        for kind in ("layer","snapshot"):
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
    for name, (path, count) in expected.items():
        if len(found[name]) != count:
            raise ValueError(f"{path} needs {count} {name} sites, found {len(found[name])}")
    return found


sources = {path: (base / path).read_text() for path, _ in expected.values()}
sites = locate(sources)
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
owners = {name: Path(f"{name}-abi/{name}.rs").read_text() for name in ("layer","snapshot")}
# High bits corrupt a result only after the actual operation has run.
substitutions = {
    "layer_put": "arg_result[0] ^= 1;",
    "layer_finish": "arg_report[3] ^= 1;",
    "snapshot_acquire": "arg_projected[0] ^= 1;",
    "snapshot_retire": "return Ok(2);",
}
labels = []
for index, (name, lines) in enumerate(sites.items()):
    path = expected[name][0]
    arms = []
    for line in lines:
        arms.append(f"{line} => 1u64 << {len(labels)},")
        labels.append(f"{path}:{line} {name}")
    owner, _, method = name.partition("_")
    if owner in owners:
        code = owners[owner]
        marker = f"pub fn r#{method}("
        assert code.count(marker) == 1
        code = code.replace(marker, "#[track_caller]\n    " + marker)
        start = code.index("let pair = unsafe", code.index(marker))
        end = code.index("status((pair >> 32) as u32)?;", start) + len("status((pair >> 32) as u32)?;")
        owners[owner] = code[:start] + f"""
        let caller = std::panic::Location::caller();
        let bit = if caller.file().ends_with("/{path}") {{
            match caller.line() {{ {' '.join(arms)} _ => 0u64 }}
        }} else {{ 0u64 }};
        if crate::kv::bypass(1u64 << {index}) {{ return Ok(Default::default()); }}
        {code[start:end]}
        if crate::kv::bypass(1u64 << {59+list(substitutions).index(name)}) {{ {substitutions[name]} }}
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
    if crate::kv::bypass((1u64 << {index}) | (bit << {len(sites)}) & {("u64::MAX" if len(lines)>1 else "0")}) {{ return Ok(out_ret); }}
{match[0]}
    if st == 0 && crate::kv::recording() {{ crate::kv::observed({index}, bit); }}
""" + binding[match.end():]
for name, code in owners.items():
    Path(name+"-tracked.rs").write_text(code)
assert 0 < len(sites) <= len(labels) <= 63
# Each repeated ordinary entry has a second set of skip bits.
assert all(len(sites)+i < 59 for i,line in enumerate(labels) if len(sites[line.split()[1]])>1)
Path("tracked.rs").write_text(binding)
Path("entry-names").write_text("\n".join(sites)+"\n")
Path("call-sites").write_text("\n".join(labels)+"\n")
