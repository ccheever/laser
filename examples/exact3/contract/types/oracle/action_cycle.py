"""Reproduce the missing file-wide action pass. Success confirms the gap."""
import json
import os
from pathlib import Path
import shutil

if "LANE_ROOT" in os.environ:
    lane = Path(os.environ["LANE_ROOT"])
    os.environ["TMPDIR"] = str(lane/"scratch")
    os.environ.setdefault("RUST_TREE", str(lane/"rust"))
elif "RUST_TREE" not in os.environ:
    os.environ["RUST_TREE"] = os.environ["EXACT3_BASE"]

import live
import run as ctx

# Use exactly the bytes on which the stock checker and expand_file agreed.
ctx.build_reference()
ctx.run("rustc", "--edition=2021", "-O", "-Clto=thin", "-Cpanic=abort",
        Path(__file__).resolve().with_suffix(".rs"), *ctx.dependencies(),
        "--extern", ctx.external("contract_syntax"), "--extern", ctx.external("contract_types"),
        "-o", ctx.work/"cycle", cwd=ctx.rust)
error = ctx.run("./cycle").strip()
assert error == "syntax-call-cycle 47 7 5", error
print("Rust control accepted, recursive child refused", error)

for module in live.PROVIDER.glob("*.lsrk"):
    shutil.copy(module, ctx.work)
# Reuse the source reader, normalization buffers and lease checks verbatim.
fixture = Path("oracle/test_expansion.lsrk").read_text()
start = fixture.index("  var raw:")
end = fixture.index("  var found:", start)
assert "cs_source_normalize(" in fixture[start:end]
body = """from "document.lsrk" import CsAstLease, CsAstEntry, CsAstEdge, cs_ast_empty, cs_file_declaration, cs_ast_child
from "source.lsrk" import CsSourceReply, cs_source_read, cs_source_normalize
from "expanded.lsrk" import CsExpandedView, CsThunkView, CsOwnerView, CsInstanceView, CsOwnedView, CsRetainedCall, cs_expanded_begin, cs_expanded_live
from "expand_views.lsrk" import cs_expand_checked_tables
from "action_roots.lsrk" import CsActionRoots, cs_expand_action_roots

fn ct_cycle_gap(src: Slice[u8], edit scratch: Slice[u64]) -> bool:
""" + fixture[start:end] + """
  let child=cs_file_declaration(lease: b, edit entries: right, edit links: lb, field: 26, index: 1)
  if child>=b.rows: return false
  let action=cs_ast_child(lease: b, edit entries: right, edit links: lb, node: child, field: 10, index: 0)
  if action>=b.rows: return false
  var instances: Arena[CsInstanceView]=arena_new(0)
  var owners: Arena[CsOwnedView]=arena_new(0)
  var calls: Arena[CsRetainedCall]=arena_new(0)
  var refused: Arena[u32]=arena_new(0)
  var regions: Arena[u32]=arena_new(0)
  var thunks: Arena[CsThunkView]=arena_new(0)
  var view=cs_expanded_begin(lease: b, edit entries: right, edit links: lb, cells: payload.as_slice(), edit instances:, edit owners:, mode: 0, capture_callers: true)
  if not cs_expanded_live(view:, lease: b) or view.sealed!=0 or view.original==child: return false
  let before=cs_expand_action_roots(edit view:, edit lease: b, edit entries: right, edit links: lb, edit owners:, edit errors: refused, edit rows: dst.as_mut_slice(), edit cells: payload.as_mut_slice(), edit ranges: spans.as_mut_slice(), edit kinds: types.as_mut_slice(), edit edges: items.as_mut_slice(), edit text: bytes.as_mut_slice(), edit scratch: stack.as_mut_slice(), hygienic: false)
  if before.status!=3 or before.generation!=0: return false
  let result=cs_expand_checked_tables(edit view:, edit lease: b, edit entries: right, edit links: lb, edit instances:, edit owners:, edit calls:, edit rows: dst.as_mut_slice(), edit cells: payload.as_mut_slice(), edit ranges: spans.as_mut_slice(), edit kinds: types.as_mut_slice(), edit edges: items.as_mut_slice(), edit text: bytes.as_mut_slice(), edit errors: refused, compiled: raw.as_slice().take(0), sites: raw.as_slice().take(0), restrict_sites: false, edit regions:, edit thunks:)
  if result!=0 or view.sealed!=1 or view.instances!=1: return false
  let after=cs_expand_action_roots(edit view:, edit lease: b, edit entries: right, edit links: lb, edit owners:, edit errors: refused, edit rows: dst.as_mut_slice(), edit cells: payload.as_mut_slice(), edit ranges: spans.as_mut_slice(), edit kinds: types.as_mut_slice(), edit edges: items.as_mut_slice(), edit text: bytes.as_mut_slice(), edit scratch: stack.as_mut_slice(), hygienic: false)
  return after.status==0 and after.generation==b.generation and after.checked==view.root and view.errors==0 and refused.len==0
"""
native = wasm = body
for i in range(2):
    src = ctx.lit((ctx.work/f"case{i}").read_bytes())
    native += f"""
pub fn test_cycle_{i}() -> bool:
  var scratch: FixedArray[u64,4096]=fixed_new()
  return ct_cycle_gap(src: {src}, edit scratch: scratch.as_mut_slice())
"""
    wasm += f"""
@export_abi
pub fn ct_expansion_{i}(edit scratch: Slice[u64]) -> bool:
  return ct_cycle_gap(src: {src}, edit scratch:)
"""
(ctx.work/"cycle.lsrk").write_text(native)
(ctx.work/"wasm_cycle.lsrk").write_text(wasm)
tests = json.loads(ctx.run(ctx.laser, "test", "cycle.lsrk", "--json"))
assert tests["ok"] and tests["passed"] == 2
assert set(tests["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
print("Native", ctx.verify("cycle.lsrk"))
ctx.run(ctx.laser, "build", "wasm_cycle.lsrk", "--lean", "--release", "--target=wasm32",
        "-o", "cycle.wasm")
assert int(ctx.run("node", ctx.root/"oracle/expansion.js", "cycle.wasm")) == 2
print("Wasm", ctx.verify("wasm_cycle.lsrk", "--target=wasm32"))
print("Gap reproduced on both inputs. K draft status 3, sealed status 0, no child diagnostic.")
