#!/usr/bin/env python3
"""[inferred] Whole-image pinned decoder and ABI audit; no lake/build/network."""
import argparse
from collections import Counter
import sys
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess

ROOT = Path(__file__).resolve().parents[3]
HERE = ROOT / 'showcase/decomp'
MODEL = Path(os.environ.get('DECOMP_MODEL_ROOT', '/Users/ccheever/projects/laser/validator'))
PIN = (ROOT / 'validator/lean-toolchain').read_text().strip()
LEAN = Path(os.environ.get('DECOMP_LEAN', str(Path.home() / '.elan/toolchains' /
            PIN.replace('/', '--').replace(':', '---') / 'bin/lean')))


def run(args, **kw):
    return subprocess.check_output([str(a) for a in args], text=True, **kw)


AUDIT_LEAN = r'''import Validator.Arm64.Decode
open Validator.Arm64
-- [inferred] Sufficient syntactic ABI audit on the *decoded* instructions.
def gp (r : Reg) (sp := false) : List String :=
  if r.toNat == 31 then (if sp then ["sp"] else []) else [s!"x{r.toNat}"]
def vr (r : Reg) : List String := [s!"v{r.toNat}"]
def rhsRegs : Operand → List String
  | .imm _ => [] | .shifted r _ _ | .extended r _ _ => gp r
def addrRegs : Address → List String
  | .reg r _ _ => gp r | _ => []
def wb (r : Reg) : Address → List String
  | .pre _ | .post _ => gp r true | _ => []
def access : Instr → List String × List String
  | .addSub _ _ f d n o => (gp n true ++ rhsRegs o, gp d (!f))
  | .logical _ o _ d n rhs => (gp n ++ rhsRegs rhs, gp d (o != .ands))
  | .moveWide _ o d _ _ => (if o == .movk then gp d else [], gp d)
  | .bitfield _ _ d n _ _ | .bit _ _ d n => (gp n, gp d)
  | .shiftVar _ _ d n m => (gp n ++ gp m, gp d)
  | .multiply _ _ d n m a => (gp n ++ gp m ++ gp a, gp d)
  | .adr _ d _ => ([], gp d)
  | .branch l _ => ([], if l then ["x30"] else [])
  | .branchCond _ _ => ([], [])
  | .compareBranch _ _ t _ | .testBranch _ t _ _ => (gp t, [])
  | .branchReg n _ => (gp n, [])
  | .condCompare _ _ n o _ _ => (gp n ++ rhsRegs o, [])
  | .select _ _ d n m _ => (gp n ++ gp m, gp d)
  | .memory l s t n a =>
    let tregs := if s == .q then vr t else gp t
    (gp n true ++ addrRegs a ++ (if l then [] else tregs),
     wb n a ++ (if l then tregs else []))
  | .pair l _ t u n a =>
    (gp n true ++ addrRegs a ++ (if l then [] else gp t ++ gp u),
     wb n a ++ (if l then gp t ++ gp u else []))
  | .literal v t _ => ([], if v then vr t else gp t)
  | .vecMovi d _ _ => ([], vr d)
  | .vecDup d n i => (if i.isSome then vr n else gp n, vr d)
  | .vecTbl d n m | .vecLogical _ d n m | .vecExt d n m _ => (vr n ++ vr m, vr d)
  | .vecCompare _ d n m => (vr n ++ (m.toList.flatMap vr), vr d)
  | .vecShift _ _ d n _ | .vecShrn d n _ | .vecReduce _ d n => (vr n, vr d)
  | .vecToGP _ _ d n _ => (vr n, gp d)
  | .vecIns _ d n _ => (vr d ++ gp n, vr d)
def main (args : List String) : IO Unit := do
  let text ← IO.FS.readFile args.head!
  for line in text.splitOn "\n" do
    unless line.isEmpty do
      let w := BitVec.ofNat 32 line.toNat!
      let some (form, i) := decodeWithForm w
        | throw (IO.userError s!"undecodable {line}")
      let (reads, writes) := access i
      for r in reads ++ writes do
        if ["sp", "x18", "x29"].contains r then
          throw (IO.userError s!"forbidden access {r}: {line}")
      for r in writes do
        if ((List.range 11).map (fun j => s!"x{19+j}") ++
            (List.range 8).map (fun j => s!"v{8+j}")).contains r then
          throw (IO.userError s!"callee-save write {r}: {line}")
      match i with
      | .branch true _ => throw (IO.userError "call")
      | .branchReg r ret =>
        unless ret && r.toNat == 30 do throw (IO.userError "indirect transfer")
      | _ => pure ()
      IO.println s!"{line}|{form}|{String.intercalate "," reads}|{String.intercalate "," writes}"
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--arm', choices=['d-words', 'd-words2'], default='d-words')
    parser.add_argument('--binary', type=Path, default=HERE / 'harness/target/release/decomp-harness')
    parser.add_argument('--out', type=Path)
    args = parser.parse_args()
    suffix = '2' if args.arm == 'd-words2' else ''
    raw = HERE / f'bench/raw/proto-audit{suffix}'
    assert LEAN.is_file(), f'cached pinned Lean missing: {LEAN}'
    raw.mkdir(parents=True, exist_ok=True)
    pins = {}
    paths = sorted((ROOT / 'validator/Validator/Arm64').glob('*.lean'))
    paths += [ROOT / 'validator/Validator/Core.lean']
    for path in paths:
        relative = path.relative_to(ROOT / 'validator')
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        assert digest == hashlib.sha256((MODEL / relative).read_bytes()).hexdigest(), relative
        pins[str(relative)] = digest
    source = HERE / f'proto/decode{suffix}.s'
    obj = raw / 'decode.o'
    run(['clang', '-c', source, '-o', obj])
    assert not run(['otool', '-r', obj]).splitlines()[1:], 'unexpected relocation'
    words = [int(w, 16) for line in run(['otool', '-s', '__TEXT', '__text', obj]).splitlines()[2:]
             for w in line.split()[1:]]
    wordfile = raw / 'words.txt'
    wordfile.write_text(''.join(str(w) + '\n' for w in words))
    driver = raw / 'Audit.lean'
    driver.write_text(AUDIT_LEAN)
    try:
        result = run([sys.executable, Path.home() / 'projects/laser-lanes/_orch/lean-guard.py',
                      raw / 'lean-guard.log', LEAN, '--run', driver, wordfile], cwd=ROOT / 'validator',
                     env={**os.environ, 'LEAN_PATH': str(MODEL / '.lake/build/lib/lean'),
                          'LEAN_NUM_THREADS': '1', 'LAKE_JOBS': '1'})
    finally:
        driver.rename(raw / 'Audit.source.txt')
    result = (raw / 'lean-guard.log').read_text()
    (raw / 'decoder.log').write_text(result)
    forms, reads, writes = Counter(), Counter(), Counter()
    rows = []
    assert len(result.splitlines()) == len(words)
    for pc, line in enumerate(result.splitlines()):
        word, form, rd, wr = line.split('|')
        r, w = rd.split(',') if rd else [], wr.split(',') if wr else []
        forms[form] += 1
        reads.update(r)
        writes.update(w)
        rows.append(dict(pc=pc*4, word=f'{int(word):08x}', form=form, reads=r, writes=w))
    code = struct.pack('<'+'I'*len(words), *words)
    binary = args.binary.resolve()
    linked = run(['otool', '-s', '__TEXT', '__text', binary]).splitlines()[2:]
    linked_words = [int(w, 16) for line in linked for w in line.split()[1:]]
    linked_code = struct.pack('<'+'I'*len(linked_words), *linked_words)
    assert linked_code.count(code) == 1, 'audited image differs from linked image'
    address = int(linked[0].split()[0], 16) + linked_code.index(code)
    symbol = next(line for line in run(['nm', '-n', binary]).splitlines()
                  if line.endswith(f' _lz4_block_decode{suffix}'))
    assert int(symbol.split()[0], 16) == address, 'entry differs from image start'
    report = dict(status='[observed] Exact-word decode and syntactic ABI audit; no proof',
                  arm=args.arm, source=str(source.relative_to(ROOT)),
                  lean_toolchain=PIN, model_pins=pins,
                  source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                  image_sha256=hashlib.sha256(code).hexdigest(),
                  binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                  linked_entry=f'{address:x}', linked_image_matches=True,
                  code_words=len(words), decoded=len(rows), distinct_forms=len(forms), forms=forms,
                  reads=reads, writes=writes, forbidden_accesses=0, calls=0, words=rows)
    out = args.out or HERE / ('bench/recorded/2026-11-01-bold-audit.json' if suffix
                            else 'bench/recorded/2026-10-31-proto-audit.json')
    # Keep each word readable without turning a 250-word audit into 4,000 lines.
    formatted = json.dumps({**report, 'words': []}, indent=2)
    word_rows = ',\n    '.join(json.dumps(row) for row in rows)
    formatted = formatted.replace('"words": []', '"words": [\n    ' + word_rows + '\n  ]')
    out.write_text(formatted + '\n')
    print(f'{len(rows)}/{len(words)} words decode; {len(forms)} distinct forms; ABI audit passes')
    print(out)


if __name__ == '__main__':
    main()
