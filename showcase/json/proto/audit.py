#!/usr/bin/env python3
"""[inferred] Assemble, decode every code word in the pinned model, audit ABI.

Uses an existing byte-matching warm model, never lake/build/network. Model
root can be overridden with JSON_MODEL_ROOT. Evidence is not a proof.
"""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess

ROOT = Path(__file__).resolve().parents[3]
RAW = ROOT / 'showcase/json/bench/raw/stage1'
MODEL = Path(os.environ.get('JSON_MODEL_ROOT', '/Users/ccheever/projects/laser/validator'))


def run(args, **kw):
    return subprocess.check_output([str(a) for a in args], text=True, **kw)


def image(path, name, code_end=None):
    obj = RAW / (name + '.o')
    run(['clang', '-c', path, '-o', obj])
    lines = run(['otool', '-s', '__TEXT', '__text', obj]).splitlines()[2:]
    words = [int(w, 16) for line in lines for w in line.split()[1:]]
    data = struct.pack('<' + 'I' * len(words), *words)
    if code_end is not None:
        code_size = data.index(code_end)
        # [inferred] Alignment NOPs are unreachable, outside code bitmap.
        while code_size >= 4 and words[code_size//4-1] == 0xd503201f:
            code_size -= 4
    else:
        code_size = len(data)
    # [inferred] Alignment can only follow a return, never executable code.
    for i, word in enumerate(words[:code_size//4]):
        if word == 0xd503201f:
            j = i - 1
            while j >= 0 and words[j] == 0xd503201f:
                j -= 1
            assert j >= 0 and words[j] == 0xd65f03c0, 'reachable alignment NOP'
    code = [(i * 4, w) for i, w in enumerate(words[:code_size//4]) if w != 0xd503201f]
    assert not run(['otool', '-r', obj]).splitlines()[1:], 'unexpected relocation'
    return dict(name=name, source=str(path.relative_to(ROOT)), image_bytes=len(data),
                code_words=len(code), sha256=hashlib.sha256(data).hexdigest(), code=code)


LEAN = r'''import Validator.Arm64.Decode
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
    RAW.mkdir(parents=True, exist_ok=True)
    pins = {}
    for path in sorted((ROOT / 'validator/Validator').rglob('*.lean')):
        relative = path.relative_to(ROOT / 'validator')
        if str(relative).startswith('Validator/Arm64/') or str(relative) == 'Validator/BitVec.lean':
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            assert digest == hashlib.sha256((MODEL / relative).read_bytes()).hexdigest(), relative
            pins[str(relative)] = digest
    first_table = bytes([2]*8+[128]*4+[33,1,21,73])
    reports = [image(ROOT / 'showcase/json/proto/stage1.s', 'stage1', first_table),
               image(ROOT / 'showcase/json/proto/strings.s', 'strings'),
               image(ROOT / 'showcase/utf8/arm-d/validate.s', 'utf8', first_table)]
    assert reports[2]['sha256'] == '2887d9b8f7b6d6d7c16882478fc486847fda202e7d81d58f36c2c3da76827301'
    symbols = run(['nm', '-n', RAW / 'stage1.o']).splitlines()
    split = next(int(s.split()[0], 16) for s in symbols if s.endswith(' _json_stage1_index'))
    reports[0]['entry_code_words'] = {
        'json_stage1': sum(pc < split for pc, _ in reports[0]['code']),
        'json_stage1_index': sum(pc >= split for pc, _ in reports[0]['code']),
    }
    lean = RAW / 'Audit.lean'
    lean.write_text(LEAN)
    all_words = sorted({w for r in reports for _, w in r['code']})
    word_file = RAW / 'words.txt'
    word_file.write_text(''.join(str(w) + '\n' for w in all_words))
    try:
        result = run(['lean', '--run', lean, word_file], cwd=ROOT / 'validator',
                     env={**os.environ, 'LEAN_PATH': str(MODEL / '.lake/build/lib/lean'), 'LEAN_NUM_THREADS':'1'})
    finally:
        lean.rename(RAW / 'Audit.source.txt')
    (RAW / 'decoder.log').write_text(result)
    decoded = {}
    for line in result.splitlines():
        word, form, reads, writes = line.split('|')
        decoded[int(word)] = (form, reads.split(',') if reads else [], writes.split(',') if writes else [])
    for r in reports:
        forms, reads, writes = Counter(), Counter(), Counter()
        for _, word in r.pop('code'):
            form, rd, wr = decoded[word]
            forms[form] += 1
            reads.update(rd)
            writes.update(wr)
        r.update(forms=forms, reads=reads, writes=writes, decoded=sum(forms.values()), forbidden_accesses=0)
        print(f"{r['name']}: {r['decoded']}/{r['code_words']} words decode, ABI audit passes")
    (RAW / 'audit.json').write_text(json.dumps(dict(images=reports, model_pins=pins), indent=2)+'\n')
    # [inferred] Negative decoder probes identify shortcuts we must not use.
    probe = RAW / 'probe.s'
    probe.write_text('''.text
pmull v0.1q, v1.1d, v2.1d
addp v0.16b, v1.16b, v2.16b
add v0.16b, v1.16b, v2.16b
tbx v0.16b, {v1.16b}, v2.16b
shl v0.8h, v1.8h, #6
str q0, [x3]
''')
    probes = image(probe, 'probe')['code']
    probe_words = RAW / 'probe.txt'
    probe_words.write_text(''.join(str(w)+'\n' for _, w in probes))
    probe_lean = RAW / 'Probe.lean'
    probe_lean.write_text(r'''import Validator.Arm64.Decode
def main (args : List String) : IO Unit := do
  let text ← IO.FS.readFile args.head!
  for line in text.splitOn "\n" do
    unless line.isEmpty do
      let result := Validator.Arm64.decodeWithForm (BitVec.ofNat 32 line.toNat!)
      IO.println s!"{line}|{result.isSome}"
''')
    try:
        result = run(['lean', '--run', probe_lean, probe_words], cwd=ROOT / 'validator',
                     env={**os.environ, 'LEAN_PATH': str(MODEL / '.lake/build/lib/lean'), 'LEAN_NUM_THREADS':'1'})
    finally:
        probe_lean.rename(RAW / 'Probe.source.txt')
    rows = []
    assert len(result.splitlines()) == 6
    for name, line, expected in zip(['pmull', 'addp.16b', 'add.16b', 'tbx', 'shl.8h', 'str.q'],
                                    result.splitlines(), [False]*4+[True]*2):
        word, accepted = line.split('|')
        assert (accepted == 'true') == expected, (name, accepted)
        rows.append(dict(form=name, word=f'{int(word):08x}', decodes=expected))
    (RAW / 'missing-forms.json').write_text(json.dumps(rows, indent=2)+'\n')
    print('negative probes: PMULL, ADDP, vector ADD, TBX absent; SHL and STR Q present')


if __name__ == '__main__':
    main()
