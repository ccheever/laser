"""Replay consumer-owned role and text vectors against the published K modules."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile

style = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(style / "oracle"))
from focus import focus
from test_report import complete

cli = style.parents[1] / "contract/cli/bake"
laser = os.environ["LASER"]


def call(*args):
    return subprocess.check_output(args, text=True)


def literal(data):
    return 'b"' + ''.join('\\x%02x' % x for x in data) + '"'


def replay(cases):
    text = '''
fn ks_cli_text_loan(input,answer: Slice[u8],direction: u32) -> bool:
	facets fuel
	var rows: FixedArray[u32,12]=fixed_new()
	var nodes: FixedArray[u64,6]=fixed_new()
	nodes[3]=1
	nodes[5]=2
	var tree=ks_style_tree_new()
	tree.nodes=3
	let dir=ks_style_node_ref_value(direction:,fontSizeBits: 0)
	let font=ks_style_node_ref_value(direction: 0,fontSizeBits: input.read_u32_le(12))
	if not ks_style_node_ref_set(edit rows: rows.as_mut_slice(),slot: 1,own: 1,written: 1,starts: 0,bare: 0,local: dir,platform: 0,text: 0): return false
	if not ks_style_node_ref_set(edit rows: rows.as_mut_slice(),slot: 2,own: 2,written: 2,starts: 0,bare: 0,local: font,platform: 0,text: 0): return false
	let loan=ks_style_node_ref_lend(tree:,nodes: nodes.as_slice(),rows: rows.as_slice(),slot: 3,documentMask: 0,document: 0)
	if ks_style_node_ref_computed_row(node: loan,property: 42)!=direction: return false
	if ks_style_node_ref_computed_row(node: loan,property: 64)!=input.read_u32_le(12): return false
	var header: FixedArray[u8,HEADER]=fixed_new()
	for i in 0..<input.len:
		if i>=12 and i<16: header[i]=255
		else: header[i]=input[i]
	if ks_style_node_ref_layout(node: loan,edit header: header.as_mut_slice().take_mut(48))!=direction: return false
	if not header.as_slice().eq_at(0,input): return false
	var dst: FixedArray[u8,OUTPUT]=fixed_new()
	var marks: FixedArray[u8,TEXT]=fixed_new()
	var glyphs: FixedArray[f32,TEXT]=fixed_new()
	dst[answer.len]=99
	let n=cli_layout_text(s: header.as_slice().take(input.len),edit d: dst.as_mut_slice().take_mut(answer.len),edit marks: marks.as_mut_slice(),edit glyphs: glyphs.as_mut_slice())
	return n==as_i64(answer.len) and dst[answer.len]==99 and dst.as_slice().eq_at(0,answer)

'''
    cap = max(len(a) for a, _ in cases)
    size = max(len(b) for _, b in cases)
    text = text.replace("HEADER", str(cap)).replace("OUTPUT", str(size + 1)).replace("TEXT", str(max(1, cap - 48)))
    for i, (data, result) in enumerate(cases):
        assert len(data) >= 48 and result
        text += f"""@export_abi
pub fn test_cli_loan_{i}() -> bool:
	facets fuel
	return ks_cli_text_loan(input: {literal(data)},answer: {literal(result)},direction: {i%2})

"""
    return text


def layout(tmp):
    cases = [(bytes.fromhex(s), bytes.fromhex(out)) for kind, s, out in
             (row.split("\t") for row in (cli / "oracle/vectors.tsv").read_text().splitlines())
             if kind == "text_leaf"]
    assert cases
    call(sys.executable, "-B", style / "shared/vendor.py", tmp / "api.lsrk", "computed")
    source = call(sys.executable, "-B", cli / "join.py")
    source = "\n".join(line for line in source.splitlines() if not line.startswith("from "))
    marker = "\n// End of CLI declarations.\n"
    body = focus(source + marker, marker, "cli_layout_text")
    assert (cli / "text_leaf.lsrk").read_text().split("@export_abi\n")[1].strip() in body
    shutil.copy(cli / "vendor/base/text.lsrk", tmp)
    host = tmp / "loans.lsrk"
    host.write_text('from "text.lsrk" import base_validate, base_scalar, base_whitespace\n'
                    'from "api.lsrk" import KsTreeBatch, ks_style_tree_new, ks_style_node_ref_value, ks_style_node_ref_set, ks_style_node_ref_lend, ks_style_node_ref_computed_row, ks_style_node_ref_layout\n'
                    + body.replace("@export_abi\n", "") + replay(cases))
    check("cli_layout_text", host, len(cases), [
        ("node>>31", "node>>30"),
        ("header[12+i]", "header[16+i]"),
    ])


def lower(tmp):
    reference = style.parents[1] / "contract/lower/design/oracle/private.jsonl"
    rows = [json.loads(line) for line in reference.read_text().splitlines()]
    cases = [row for row in rows if row[0] in ("role", "admit")]
    assert {row[0] for row in cases} == {"role", "admit"}
    call(sys.executable, "-B", style / "shared/vendor.py", tmp / "api.lsrk", "resolve")
    source = ['from "api.lsrk" import ks_theme_role_named']
    for i, row in enumerate(cases):
        name = literal(row[1].encode())
        if row[0] == "role":
            result = row[2]
            expected = "word==0xffffffffffffffff"
            if result:
                ident, canonical = result
                text = canonical.encode()
                expected = (f"word=={(ident << 32) | len(text)} and "
                            f"buf.as_slice().eq_at(0,{literal(text)})")
        else:
            ident = row[3]
            expected = "word==0xffffffffffffffff" if ident is None else f"(word>>32)=={ident}"
        source.append(f"""
@export_abi
pub fn test_lower_{row[0]}_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8,128]=fixed_new()
	let word=ks_theme_role_named(name: {name},edit dst: buf.as_mut_slice())
	return {expected}
""")
    host = tmp / "roles.lsrk"
    host.write_text("\n".join(source))
    check("lower role IDs", host, len(cases), [("name[0]!=45", "name[0]==45")])


def check(label, host, count, faults):
    def native(reject):
        tests = subprocess.run([laser, "test", host, "--json"], text=True, stdout=subprocess.PIPE)
        result = json.loads(tests.stdout)
        if not reject and result["failures"]:
            print(result["failures"][:3], flush=True)
        complete(result, [host], reject)
        assert (tests.returncode != 0) == reject
        assert result["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
        assert result["passed"] + result["failed"] == count and not result["fuel_exhausted"]
        return result

    native(False)
    wasm = host.with_suffix(".wasm")
    proof = json.loads(call(laser, "build", host, "--release", "--lean", "--target=wasm32", "-o", wasm, "--json"))
    assert proof["ok"] and proof["verification_mode"] == "lean4"
    node = json.loads(call("node", style / "oracle/wasm.mjs", wasm))
    assert len(node) == count
    module = host.parent / "api.lsrk"
    original = module.read_text()
    failed = []
    try:
        for before, after in faults:
            assert original.count(before) == 1, (before, original.count(before))
            module.write_text(original.replace(before, after))
            failed.append(native(True)["failed"])
    finally:
        module.write_text(original)
    print(label, count, proof["lean_approved"], proof["lean_total"], failed, flush=True)


if __name__ == "__main__":
    for run in (lower, layout):
        with tempfile.TemporaryDirectory() as directory:
            run(Path(directory))
