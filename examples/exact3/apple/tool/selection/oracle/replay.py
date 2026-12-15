"""Build all Rust responses into executable K assertions."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import sys
sys.path.append(str(Path(__file__).resolve().parents[2] / 'oracle'))
from projections import declarations

ROOTS = ["SceneImageView", "ImageLoader", "ImageDecodeScheduler", "ImageDiskCache",
         "ImagePixels", "exact_images_clock_shown_create", "exact_images_snapshot_source"]

def byte_literal(value):
    return 'b"' + ''.join('\\x' + value[i:i+2] for i in range(0, len(value), 2)) + '"'

def rows():
    return [json.loads(row) for row in Path("oracle/vectors.jsonl").read_text().splitlines()]

def source():
    # Use the exact declarations needed by the portable graph. Pulling
    # unrelated frame walkers into Wasm would require the native Arena.
    vendor = Path("../vendor")
    types = (vendor / "plan/types.lsrk").read_text()
    alias = (vendor / "plan/code/unsettled.lsrk").read_text()
    ascii_ops = (vendor / "base/ascii.lsrk").read_text()
    parts = [types[types.index("const PLAN_NONE:"):types.index("const PLAN_MAX_COUNT:")],
             types[types.index("record PlanCode:"):types.index("record PlanBytes:")],
             types[types.index("fn plan_code_fit("):types.index("fn plan_range_iter(")],
             alias[:alias.index("// A host callback")],
             ascii_ops[ascii_ops.index("@export_abi"):ascii_ops.index("@export_abi\npub fn base_percent_custom")]]
    text = (vendor / "base/text.lsrk").read_text()
    parts.append(text[:text.index("// Exclusive field ends")])
    parts.append(text[text.index("pub fn base_scalar"):text.index("// Case data")])
    parts.extend(declarations(Path(p), Path(p).read_text()) for p in Path("order").read_text().splitlines()
                 if p and not p.startswith(("../vendor/plan/", "../vendor/base/")))
    return "\n".join(parts)

def tests(data):
    parts = [r"""pub fn test_at_selection_bad_borrow() -> bool:
	var rows: FixedArray[u32, 5]=fixed_new()
	rows[0]=4
	rows[1]=6
	rows[3]=1
	return at_selection_literal_string(derives: rows.as_slice(), pool: b"", body: b"\x07\x00\x00\x00\x00\x28")==PLAN_NONE

pub fn test_at_selection_hit_status() -> bool:
	facets fuel
	var sites: FixedArray[u32, 36]=fixed_new()
	var scratch: FixedArray[u32, 1]=fixed_new()
	sites[0]=1
	sites[1]=26
	sites[26]=PLAN_NONE
	sites[27]=PLAN_NONE
	sites[28]=2
	if at_selection_image_control_hit(sites: sites.as_slice(), edit scratch: scratch.as_mut_slice())!=2: return false
	sites[26]=1
	return at_selection_image_control_hit(sites: sites.as_slice(), edit scratch: scratch.as_mut_slice())==3

pub fn test_at_selection_roots_short() -> bool:
	facets fuel
	var dest: FixedArray[u8, 6]=fixed_new()
	dest[0]=88
	let n=at_selection_image_roots(symbols: b"ImageLoader", edit dest: dest.as_mut_slice())
	return n==PLAN_NONE and dest[0]==88

fn at_test_words(raw: Slice[u8], edit words: Slice[u32]) -> bool:
	facets no_gc, fuel
	if words.len<raw.len/4: return false
	for j in 0..<raw.len/4:
		words[j]=raw.read_u32_le(j*4)
	return true
"""]
    for i, row in enumerate(data):
        lines = [f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
        for field in ("nodes", "bindings", "events"):
            lines.append(f"\tlet {field}={byte_literal(row[field])}")
        def check(fn, args, key):
            expected = row[key] if isinstance(key, str) else key
            lines.append(f"\tif at_selection_{fn}({args})!={str(expected).lower()}: return false")
        check("required_inputs", f"nodes:, timer_count: {row['timers']}", "required")
        check("reports", "nodes:, events:", "reports")
        lines += ["\tvar props: FixedArray[u32, 3]=fixed_new()", "\tprops[0]=11",
                  "\tprops[1]=330", "\tprops[2]=112"]
        for j, answer in enumerate(row["generic"]):
            check("native_property", f"bindings:, props: props.as_slice().take({j})", answer)
        for name, answer in row["features"].items():
            args = {"navigation_chrome":"bindings:, events:, router: " + str(row["router"]).lower(),
                    "local_drops":"bindings:, events:", "keyboard_geometry":"events:"}
            check(name, args.get(name, "bindings:"), answer)
        for event, answer in row["handles"]:
            check("field_handles", f"nodes:, events:, event: {event}", answer)
        check("field_submit", "nodes:, events:", "submit")
        check("field_completion", "nodes:, events:", "completion")
        check("field_insets", "nodes:, bindings:", "field_edges")
        check("content_insets", "nodes:, bindings:, kind: 1", "text_edges")
        for field in ("code", "spans", "text"):
            lines.append(f"\tlet {field}={byte_literal(row[field])}")
        raw = b"".join(v.to_bytes(4, "little") for v in row["derives"])
        lines.append(f"\tlet raw={byte_literal(raw.hex())}")
        lines.append(f"\tvar words: FixedArray[u32, {max(1,len(raw)//4)}]=fixed_new()")
        lines.append("\tif not at_test_words(raw:, edit words: words.as_mut_slice()): return false")
        lines.append("\tlet derives=words.as_slice().take(raw.len/4)")
        args = "derives:, pool: code, spans:, text:"
        check("field_policy", "nodes:, bindings:, events:, " + args, "policy")
        check("textarea", "nodes:, bindings:, " + args, "textarea")
        check("secure_field_text", "nodes:, bindings:, " + args, "secure")
        check("growing_textarea", "bindings:, " + args, "growing")
        if row["roots"]:
            lines.append("\tvar ids: FixedArray[u8, 7]=fixed_new()")
            for value, matches in row["roots"]:
                check("image_roots", f"symbols: {byte_literal(value)}, edit dest: ids.as_mut_slice()", len(matches))
                for j, name in enumerate(matches):
                    lines.append(f"\tif ids[{j}]!={ROOTS.index(name)}: return false")
        if scene := row["scene"]:
            args = "nodes:, bindings:, derives:, pool: code, spans:, text:"
            for name, answer in scene["names"]:
                check("native", args + ", name: " + byte_literal(name.encode().hex()), answer)
            for index, result in scene["controls"]:
                check("control_kind", args.replace("nodes:,", f"nodes:, index: {index},"), result)
            sites = scene["sites"]
            raw = b"".join(v.to_bytes(4, "little") for v in sites)
            lines += [f"\tvar sites: FixedArray[u32, {len(sites)}]=fixed_new()",
                      f"\tvar scratch: FixedArray[u32, {len(sites)*2}]=fixed_new()",
                      f"\tif not at_test_words(raw: {byte_literal(raw.hex())}, edit words: sites.as_mut_slice()): return false"]
            check("image_control_hit", "sites: sites.as_slice(), edit scratch: scratch.as_mut_slice()", int(scene["hit"]))
        for j, literal in enumerate(row["literals"]):
            lines.append(f"\tlet lit{j}=at_selection_binding_literal(bindings:, p: {12*j}, derives:, pool: code)")
            if literal is None:
                lines.append(f"\tif lit{j}!=PLAN_NONE: return false")
            else:
                lines.append(f"\tif lit{j}==PLAN_NONE: return false")
                lines.append(f"\tif not at_selection_string_matches(spans:, text:, id: lit{j}, word: {byte_literal(literal)}, fold: false): return false")
        parts.append("\n".join(lines + ["\treturn true\n"]))
    return "\n".join(parts)

def replay(folder, program, data):
    path = folder / "selection_test.lsrk"
    path.write_text(program + "\n" + tests(data))
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    result = subprocess.run([env["LASER"], "test", path.name], cwd=folder, env=env,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (folder / "native.log").write_text(result.stdout)
    print(result.stdout[:950], flush=True)
    if result.returncode or "3-arm parity" not in result.stdout:
        raise SystemExit(1)
    passed, total = map(int, re.search(r"(\d+)/(\d+) passed", result.stdout).groups())
    if passed != total or total != len(data)+3:
        raise SystemExit(1)
    return passed

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        replay(Path(tmp),source(),rows())
