"""Exercise real owner rollback paths without exhausting the host.

Use a second K copy of each transaction with a bounded push. Keep the
complete unmodified implementation in each run. A rejected second write
must preserve the first entry and leave no arena suffix behind.
"""
from pathlib import Path
from textwrap import dedent

source = Path("session.lsrk").read_text()
window = dedent(source[source.index("\tfn ct_save_window("):source.index("\t// Exact consumption")])
window = window.replace("fn ct_save_window(", "fn ct_bounded_window(edit windows: Arena[CtWindow],edit runs: Arena[CtRun],edit glyphs: Arena[CtGlyph],edit octets: Arena[u8],")
# Fail just the byte arena, leaving the glyph and row pushes available.
print(window.replace("ct_bounded_window", "ct_short_text").replace(
    "octets.push(text[j])", "(octets.len<1 and octets.push(text[j]))"))
print(window.replace("windows.push(w)", "(windows.len<1 and windows.push(w))"))
packet = source[source.index("fn ct_store_words("):source.index("fn ct_compact_windows(")]
packet = packet.replace("fn ct_store_words(", "fn ct_bounded_store(")
# Also simulate exhausting the offset domain before any push.
print(packet.replace("ct_bounded_store", "ct_short_offset").replace("0xffffffff-mark", "2-mark"))
packet = packet.replace("data.push(0)", "(data.len<2 and data.push(0))")
print(packet.replace("keys.push(row)", "(keys.len<1 and keys.push(row))"))
print("""
pub fn test_ct_rollback_words() -> bool:
	facets no_gc, fuel
	var keys: Arena[CtEntry]=arena_new(0)
	var data: Arena[u32]=arena_new(0)
	var v: FixedArray[u32,2]=fixed_new()
	v[0]=80
	if not ct_bounded_store(edit keys:,edit data:,a: 1,b: 0,c: 0,words: v.as_slice().take(1)): return false
	if not ct_bounded_store(edit keys:,edit data:,a: 1,b: 0,c: 0,words: v.as_slice().take(1)): return false
	if ct_short_offset(edit keys:,edit data:,a: 2,b: 0,c: 0,words: v.as_slice()): return false
	if ct_bounded_store(edit keys:,edit data:,a: 2,b: 0,c: 0,words: v.as_slice().take(1)): return false
	if keys.len!=1 or data.len!=1: return false
	if ct_bounded_store(edit keys:,edit data:,a: 1,b: 0,c: 0,words: v.as_slice()): return false
	return keys.len==1 and keys.at(0).count==1 and data.len==1 and data.at(0)==80

pub fn test_ct_rollback_window() -> bool:
	facets no_gc, fuel
	var windows: Arena[CtWindow]=arena_new(0)
	var runs: Arena[CtRun]=arena_new(0)
	var glyphs: Arena[CtGlyph]=arena_new(0)
	var octets: Arena[u8]=arena_new(0)
	var r: FixedArray[u32,8]=fixed_new()
	var g: FixedArray[u32,5]=fixed_new()
	r[1]=1
	r[7]=1
	if ct_short_text(edit windows:,edit runs:,edit glyphs:,edit octets:,text: "ab",lang: 1,features: 0,rows: r.as_slice(),raw: g.as_slice()): return false
	if windows.len!=0 or runs.len!=0 or glyphs.len!=0 or octets.len!=0: return false
	if not ct_bounded_window(edit windows:,edit runs:,edit glyphs:,edit octets:,text: "a",lang: 1,features: 0,rows: r.as_slice(),raw: g.as_slice()): return false
	if ct_bounded_window(edit windows:,edit runs:,edit glyphs:,edit octets:,text: "b",lang: 2,features: 0,rows: r.as_slice(),raw: g.as_slice()): return false
	return windows.len==1 and windows.at(0).lang==1 and runs.len==1 and glyphs.len==1 and octets.len==1 and octets.at(0)==97
""")
