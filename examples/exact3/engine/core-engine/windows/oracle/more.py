"""Replay geometry and private completion stages from engine fixtures."""
import json
import struct
from pathlib import Path

def cases(test,lit):
    result=Path("oracle/policy.lsrk").read_text()
    modals=[]
    folds=[]
    restoration=[]
    sync=[]
    for line in Path('oracle/vectors.tsv').read_text().splitlines():
        tag,*values=line.split('\t')
        if tag=='fold':
            width,height,dual,x,gap,f=values
            packed=struct.pack("<25I",*json.loads(f))
            folds.append(f'if not ce_windows_fold_case(w: {width}, h: {height}, dual: {dual}, x: {x}, gap: {gap}, expected: {lit(packed)}): return false')
        if tag=='modal':
            group,w,h,want=values
            modals.append(f'if (ce_set_modal_container_bounds(routes: true, group: {group}, width: {w}, height: {h})==1)!={str(want=="AppRefused").lower()}: return false')
        if tag=='restore':
            schema,digest,epoch,actual,answer=values
            target={"unsupported nav snapshot schema 0":11,"nav snapshot route table digest mismatch":12,
                    "nav snapshot auth_epoch mismatch":13,"accepted":4}[answer]
            restoration.append(f'if ce_windows_decision(schema: {schema}, digest: {digest}, epoch: {epoch}, expected: {actual})!={target}: return false')
        if tag=='sync':
            before,after,applied,n=values
            sync.append(f'if ce_windows_fence_due(attached: true, seen: {before}, sample: {after})!={applied}: return false')
            sync.append(f'if ce_sync_auth_fence(seen: {before}, epoch: {after}, back: false, replies: true, routes: true, session: true, primary: false, guarded: true, issued: b"", edit keep: keep.as_mut_slice())!={29+32*int(n) if applied=="true" else 0}: return false')
    result+="""
fn ce_windows_float_equal(a, b: u32) -> bool:
    if a==b: return true
    return (a&2147483647)>2139095040 and (b&2147483647)>2139095040

@export_abi
fn test_ce_windows_fold_numbers() -> bool:
    if ce_windows_float_equal(a: 0, b: 2147483648): return false
    if ce_windows_float_equal(a: 2139095040, b: 2143289344): return false
    return ce_windows_float_equal(a: 4290772993, b: 2143289344)

fn ce_windows_fold_case(w, h: u32, dual: bool, x, gap: u32, expected: Slice[u8]) -> bool:
    facets no_gc, fuel
    var f: FixedArray[u32,25]=fixed_new()
    if not ce_set_fold_geometry(width: w, height: h, dual:, x:, gap:, edit fold: f.as_mut_slice()): return false
    for i in 0..<25:
        let word=expected.read_u32_le(i*4)
        if i<4 or i==8:
            if f[i]!=word: return false
        else if not ce_windows_float_equal(a: f[i], b: word): return false
    if x==0 and gap==0:
        if not ce_set_dual_screen(width: w, height: h, dual:, edit fold: f.as_mut_slice()): return false
        for j in 0..<25:
            let word=expected.read_u32_le(j*4)
            if j<4 or j==8:
                if f[j]!=word: return false
            else if not ce_windows_float_equal(a: f[j], b: word): return false
    return true

fn ce_windows_decision(schema: u32, digest, epoch, expected: u64) -> u32:
    let a=ce_restore_nav_snapshot(stage: 1, routes: true, schema:, expected: 0, actual: 0, session: false, table: false, guard: 0, accepted: false)
    if a!=2: return a
    let b=ce_restore_nav_snapshot(stage: 2, routes: true, schema:, expected:, actual: digest, session: false, table: false, guard: 0, accepted: false)
    if b!=3: return b
    return ce_restore_nav_snapshot(stage: 3, routes: true, schema:, expected: 1, actual: epoch, session: true, table: true, guard: 0, accepted: false)
""".replace("    ","\t")
    if not folds: return result
    assert len(folds)==70 and len(modals)==60 and len(restoration)==4 and len(sync)==4
    result+=test("modal",modals)+test("restore",restoration)
    result+=test("sync",["var keep: FixedArray[u8,1]=fixed_new()","var issued: FixedArray[u64,1]=fixed_new()"]+
                 [row.replace('issued: b""','issued: issued.as_slice().take(0)') for row in sync])
    for i in range(0,len(folds),8):
        result+=test("fold_"+str(i),folds[i:i+8])
    return result
