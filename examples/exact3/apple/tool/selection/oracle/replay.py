"""Build all Rust responses into executable K assertions."""
import json
import os
from pathlib import Path
import link_tests
import origin_tests
import registry_tests
import parent_tests
import viewport_tests
import wake_tests
import kind_tests
import tier_tests
import hint_tests
import ruling_tests
import handle_tests
import glyph_tests
import transform_tests
import conflict_tests
import roster_tests
import draw_tests
import worker_tests
import fetch_tests
import re
import subprocess
import tempfile
import sys
sys.path.append(str(Path(__file__).resolve().parents[2] / 'oracle'))
from projections import declarations, selected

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
    parts.append(selected(text, "BASE_PAGES BASE_FLAGS base_flags base_whitespace"))
    parts.append(text[text.index("pub fn base_scalar"):text.index("// Case data")])
    parts.append(selected(text, "base_emit base_encode_scalar"))
    for base in ["json", "number", "pull"]:
        path = vendor / f"base/{base}.lsrk"
        body = declarations(path, path.read_text())
        parts.append("\n".join(line for line in body.splitlines() if not line.startswith('from "')))
    parts.extend([(vendor / "base/fields.lsrk").read_text(),
                  (vendor / "base/cursor.lsrk").read_text().split("\n", 1)[1],
                  (vendor / "base/radix.lsrk").read_text()])
    parts.extend(declarations(Path(p), Path(p).read_text()) for p in Path("order").read_text().splitlines()
                 if p and not p.startswith(("../vendor/plan/", "../vendor/base/")))
    layout = (vendor / "plan/code/layout.lsrk").read_text()
    decode = (vendor / "plan/code/decode.lsrk").read_text()
    parts.insert(0, layout + "\n" + decode[decode.index("fn plan_code_width("):decode.index("fn plan_code_error(")])
    imports = 'from "types.lsrk" import AtRequiredLinks\n'
    return imports + "\n".join(parts).replace(imports, "")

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

pub fn test_at_selection_parent_status() -> bool:
	facets fuel
	var sites: FixedArray[u32, 36]=fixed_new()
	var scratch: FixedArray[u32, 1]=fixed_new()
	var nodes: FixedArray[u8, 33]=fixed_new()
	var bindings: FixedArray[u8, 12]=fixed_new()
	nodes[0]=5
	nodes[17]=1
	bindings[1]=15
	sites[0]=1
	sites[1]=26
	sites[26]=PLAN_NONE
	sites[27]=PLAN_NONE
	sites[28]=5
	if at_selection_prompt_fields(sites: sites.as_slice(), nodes: nodes.as_slice(), bindings: bindings.as_slice(), pool: b"", spans: b"", text: b"", edit scratch: scratch.as_mut_slice())!=2: return false
	if at_selection_header_search(sites: sites.as_slice(), nodes: nodes.as_slice(), bindings: bindings.as_slice(), derives: sites.as_slice().take(0), pool: b"", spans: b"", text: b"", router: true, edit scratch: scratch.as_mut_slice())!=2: return false
	sites[26]=1
	return at_selection_header_search(sites: sites.as_slice(), nodes: nodes.as_slice(), bindings: bindings.as_slice(), derives: sites.as_slice().take(0), pool: b"", spans: b"", text: b"", router: true, edit scratch: scratch.as_mut_slice())==3

pub fn test_at_selection_roots_short() -> bool:
	facets fuel
	var dest: FixedArray[u8, 6]=fixed_new()
	dest[0]=88
	let n=at_selection_image_roots(symbols: b"ImageLoader", edit dest: dest.as_mut_slice())
	return n==PLAN_NONE and dest[0]==88

pub fn test_at_selection_stat_request() -> bool:
	facets fuel
	var path: FixedArray[u8, 16]=fixed_new()
	var short: FixedArray[u8, 14]=fixed_new()
	var exact: FixedArray[u8, 15]=fixed_new()
	short[0]=33
	path[0]=55
	if at_selection_canvas_entry(nodes: b"", resident: true, compile_only: false, completion: 0, edit path: path.as_mut_slice())!=2: return false
	if at_selection_canvas_entry(nodes: b"", resident: false, compile_only: true, completion: 0, edit path: path.as_mut_slice())!=0: return false
	if at_selection_canvas_entry(nodes: b"", resident: false, compile_only: false, completion: 0, edit path: short.as_mut_slice())!=-15: return false
	if short[0]!=33 or path[0]!=55: return false
	if at_selection_canvas_entry(nodes: b"", resident: false, compile_only: false, completion: 0, edit path: exact.as_mut_slice())!=15: return false
	if not exact.as_slice().eq_at(0,b"data/Cargo.toml"): return false
	path[15]=88
	if at_selection_app_drawers_requested(nodes: b"", compile_only: true, completion: 0, edit path: path.as_mut_slice())!=0: return false
	if path[0]!=55: return false
	if at_selection_app_drawers_requested(nodes: b"", compile_only: false, completion: 0, edit path: short.as_mut_slice())!=-15: return false
	if path[0]!=55: return false
	if at_selection_app_drawers_requested(nodes: b"", compile_only: false, completion: 0, edit path: exact.as_mut_slice())!=15: return false
	if not exact.as_slice().eq_at(0,b"data/Cargo.toml") or short[0]!=33: return false
	if at_selection_app_drawers_requested(nodes: b"", compile_only: false, completion: 0, edit path: path.as_mut_slice())!=15: return false
	return path.as_slice().eq_at(0,b"data/Cargo.toml") and path[15]==88

fn at_test_words(raw: Slice[u8], edit words: Slice[u32]) -> bool:
	facets no_gc, fuel
	if words.len<raw.len/4: return false
	for j in 0..<raw.len/4:
		words[j]=raw.read_u32_le(j*4)
	return true
"""]
    parts.append(draw_tests.CHECK)
    for i, row in enumerate(data):
        if "publish" in row or "fetch_calls" in row:
            parts.append(fetch_tests.test_lines(i, row, byte_literal))
            continue
        if "worker_calls" in row:
            parts.append(worker_tests.test_lines(i, row, byte_literal))
            continue
        if "draw_answer" in row:
            parts.append(draw_tests.test_lines(i, row, byte_literal))
            continue
        if "roster" in row:
            parts.append(roster_tests.test_lines(i, row, byte_literal))
            continue
        if "pan_masks" in row or "gesture_styles" in row:
            parts.append(conflict_tests.test_lines(i, row, byte_literal))
            continue
        if "transforms" in row:
            parts.append(transform_tests.test_lines(i, row, byte_literal))
            continue
        if "glyph" in row:
            parts.append(glyph_tests.test_lines(i,row,byte_literal))
            continue
        if "invalid_handles" in row:
            parts.append(handle_tests.test_lines(i,row,byte_literal))
            continue
        if "rulings" in row:
            parts.append(ruling_tests.test_lines(i,row,byte_literal))
            continue
        if "native_hints" in row and "tabs" in row:
            parts.append(hint_tests.test_lines(i,row,byte_literal))
            continue
        if "display_rows" in row:
            parts.append(tier_tests.test_lines(i, row, byte_literal))
            continue
        if "kind_rows" in row:
            parts.append(kind_tests.test_lines(i, row, byte_literal))
            continue
        if "wake_rows" in row:
            parts.append(wake_tests.test_lines(i, row, byte_literal))
            continue
        if "viewport_rows" in row:
            parts.append(viewport_tests.test_lines(i, row, byte_literal))
            continue
        if "parents" in row:
            parts.append(parent_tests.test_lines(i, row, byte_literal))
            continue
        if "styles" in row:
            lines = [f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
            for field in ["nodes","bindings"]:
                lines.append(f"\tlet {field}={byte_literal(row[field])}")
            for fn,answer in row["styles"].items():
                args = "nodes:, bindings:" if fn in ("text_styles","typography") else "bindings:"
                lines.append(f"\tif at_selection_{fn}({args})!={str(answer).lower()}: return false")
            parts.append("\n".join(lines+["\treturn true\n"]))
            continue
        if "registry_case" in row or "grid_fragment" in row:
            parts.append(registry_tests.test_lines(i, row, byte_literal))
            continue
        if "origin_fixture" in row or "opener" in row:
            parts.append(origin_tests.test_lines(i, row, byte_literal))
            continue
        if "link_case" in row:
            parts.append(link_tests.test_lines(i, row, byte_literal))
            continue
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
        if row["access"]:
            for fn,answer in zip(["accessibility","landmarks","status_announcements","separator_keys"],row["access"]):
                args = "nodes:, bindings:, events:" if fn=="separator_keys" else "bindings:"
                check(fn,args+", pool: code, spans:, text:",answer)
        if canvas := row["canvas"]:
            lines.append("\tvar path: FixedArray[u8, 15]=fixed_new()")
            for mode, answers in enumerate(canvas["requested"]):
                for compile_only, answer in enumerate(answers):
                    args = f"nodes:, compile_only: {str(bool(compile_only)).lower()}, completion: {mode+1}, edit path: path.as_mut_slice()"
                    check("app_drawers_requested", args, int(answer))
                    check("canvas_entry",args.replace("nodes:,","nodes:, resident: false,"),canvas["entry"][mode][compile_only])
            assert canvas["residents"]==[[True,None],[True,"same"]]
            check("canvas_entry","nodes:, resident: true, compile_only: false, completion: 0, edit path: path.as_mut_slice()",2)
            for j, (index, site, name, error) in enumerate(canvas["colours"]):
                n = len(error or "") // 2
                lines += [f"\tvar dst{j}: FixedArray[u8, {n+1}]=fixed_new()", f"\tdst{j}[{n}]=88"]
                args = (f"node: nodes.tail({index*33}).take(33), bindings:, derives:, pool: code, spans:, text:, "
                        f"site: {hex(site)}, name: {byte_literal(name)}, edit dst: dst{j}.as_mut_slice()")
                if error:
                    lines += [f"\tvar short{j}: FixedArray[u8, {n-1}]=fixed_new()",
                              f"\tshort{j}[0]=55", f"\tvar exact{j}: FixedArray[u8, {n}]=fixed_new()"]
                    check("check_canvas_colour", args.replace(f"dst{j}.", f"short{j}."), -n)
                    lines.append(f"\tif short{j}[0]!=55: return false")
                    check("check_canvas_colour", args.replace(f"dst{j}.", f"exact{j}."), n)
                    lines.append(f"\tif not exact{j}.as_slice().eq_at(0,{byte_literal(error)}): return false")
                check("check_canvas_colour", args, n)
                if error:
                    lines.append(f"\tif not dst{j}.as_slice().eq_at(0,{byte_literal(error)}): return false")
                lines.append(f"\tif dst{j}[{n}]!=88: return false")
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
            display = scene["display"]
            layout = b"".join(v.to_bytes(4, "little") for v in display)
            lines += [f"\tvar display: FixedArray[u32, {len(display)}]=fixed_new()",
                      f"\tif not at_test_words(raw: {byte_literal(layout.hex())}, edit words: display.as_mut_slice()): return false",
                      f"\tlet combined={byte_literal(scene['pool'])}"]
            for variant in scene["widgets"]:
                flags = f", canvas: {str(variant['canvas']).lower()}, all_controls: {str(variant['all']).lower()}"
                for name, expected in variant["checks"].items():
                    inputs = "rows: display.as_slice(), pool: combined" if name=="select_control" else args
                    check(name, inputs + flags, expected)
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
    link_tests.install_types(folder)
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
    if passed != total or total != len(data)+5:
        raise SystemExit(1)
    return passed

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        replay(Path(tmp),source(),rows())
