"""Differential of shared/anchors.lsrk against the events slice exports.

Run from anywhere with LASER set: python3 events/oracle/shared_anchors.py.
The published arena operations and gc_events_rows_admit, _find and
_write (mode 0) receive the same 3,000 generated samples in one K call;
each step compares the admit result, every row, the lookup of all 18
keys and the save bytes. Not part of check.sh (NOTES.md, For the lead).
"""
import sys, subprocess, os, tempfile
from pathlib import Path
C=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(C/'events/oracle')); sys.path.insert(0,str(C/'oracle'))
import mutate
from shared import internal
lib=mutate.library()+internal(C/'shared/anchors.lsrk')
test='''
fn gc_diff_same(a: GcEventsHeldRow, b: GcEventsHeldRow) -> bool:
	if a.player!=b.player or a.slot!=b.slot or a.x!=b.x or a.y!=b.y or a.width!=b.width or a.height!=b.height or a.view!=b.view: return false
	if a.phase!=b.phase or a.ray!=b.ray or a.ox!=b.ox or a.oy!=b.oy or a.oz!=b.oz or a.dx!=b.dx or a.dy!=b.dy or a.dz!=b.dz: return false
	return a.ax==b.ax and a.ay==b.ay and a.owned==b.owned

// The published arena operations and the events slice exports agree
// step by step on a generated sequence of samples.
pub fn test_gc_diff_anchors() -> bool:
	var state=gc_anchors_empty(slots: true)
	var arena: Arena[GcEventsHeldRow]=arena_new(0)
	var none: Arena[GcEventsAnchorRow]=arena_new(0)
	var rows: FixedArray[GcEventsHeldRow, 19]=fixed_new()
	var one: FixedArray[GcEventsHeldRow, 1]=fixed_new()
	var noprim: FixedArray[GcEventsAnchorRow, 1]=fixed_new()
	var a: FixedArray[u8, 1600]=fixed_new()
	var b: FixedArray[u8, 1600]=fixed_new()
	var count: u32=0
	var seed: u64=12345
	for step in 0..<3000:
		seed=(seed*1664525+1013904223)%4294967296
		let x=as_u32(seed>>8)
		let ray=as_u8((x>>9)&1)
		one[0]=GcEventsHeldRow(player: as_u8(x%3), slot: (x>>2)%2, x: as_i32(x>>3)-4000000, y: as_i32(step), width: x%7, height: x%11, view: (x>>4)%3, phase: (x>>6)%4, ray:, ox: as_i32(x%5)*as_i32(ray), oy: 2*as_i32(ray), oz: 0, dx: 0, dy: -1*as_i32(ray), dz: 0, ax: 0, ay: 0, owned: 0)
		let owned=((x>>8)&1)==1
		let code=gc_anchors_admit(edit state:, edit rows: arena, sample: one[0], owned:)
		let r=gc_events_rows_admit(edit held: rows.as_mut_slice(), count:, sample: one.as_slice(), owned:)
		if r.status!=0 or code>1 or r.at!=code or r.held!=state.held: return false
		count=r.held
		for i in 0..<count:
			if not gc_diff_same(a: arena.at(i), b: rows[i]): return false
		for p in 0..<3:
			for v in 0..<3:
				for s in 0..<2:
					let f=gc_events_rows_find(held: rows.as_slice(), count:, player: as_u8(p), view: v, slot: s)
					let g=gc_anchors_slot(state:, edit rows: arena, player: as_u8(p), view: v, slot: s)
					if (f==GC_EVENTS_BAD)!=(g==state.held): return false
					if f!=GC_EVENTS_BAD and f!=g: return false
		let n=gc_anchors_write(state:, edit primary: none, edit held: arena, edit dst: a.as_mut_slice())
		let m=gc_events_rows_write(rows: noprim.as_slice(), primary: 0, slots: rows.as_slice(), held: count, mode: 0, edit dst: b.as_mut_slice())
		if n!=m: return false
		for i in 0..<n:
			if a[i]!=b[i]: return false
	return count>0
'''
with tempfile.TemporaryDirectory() as work:
    Path(work,'diff_test.lsrk').write_text(lib+test)
    r=subprocess.run([os.environ['LASER'],'test','diff_test.lsrk','--target=native64','--pilot-fuel','200000000'],
                     cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(r.stdout[-1500:])
    sys.exit(r.returncode)
