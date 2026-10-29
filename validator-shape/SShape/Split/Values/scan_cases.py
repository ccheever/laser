#!/usr/bin/env python3
"""Propose linear, fieldwise proofs of the guarded scan paths.

@ref LLP 0002.003#34-producers — abstract intermediate states avoid kernel expansion of whole traces.
"""
from pathlib import Path
from source_cases import FIELDS
DEST=Path(__file__).resolve().parent/'Scan'
FIELDS=FIELDS.replace('BitVec.reduceOr,','BitVec.reduceOr,BitVec.reduceXOr,BitVec.reduceSetWidth,')
FIELDS += ''',frame_load_x,byte_load_x,frame_load_flags,byte_load_flags,add_x,add_flags,eor_x,eor_flags,
    descriptor,readOnly_memory,readOnly,
    show (13 : Fin 31).val = 13 from rfl,show (9 : Fin 31).val = 9 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (6 : Fin 31).val = 6 from rfl'''
def st(k):return 'state' if k==0 else f'state{k}'
def gen(name,side,indices,stop,guard,bytecond,advance):
    code=f'''import SShape.Split.Values.Scan.Asm

-- @ref LLP 0002.003#34-producers — check the actual guarded scan path with abstract intermediate fields.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm ProjectionAsm MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local irreducible] Arm64.exec

def {name}Plan : Plan := ['''+', '.join(f'({i},{side}{i})' for i in indices)+']\n'
    n=len(indices)
    code+=f'theorem {name}_aux (state : Arm64.State)\n    ('+' '.join(st(k) for k in range(1,n+1))+ ' : Arm64.State) (base : Addr)\n'
    for k,i in enumerate(indices):code+=f'    (e{k} : Arm64.exec {side}{i} {st(k)} = {st(k+1)})\n'
    code+='    (pc : state.pc = base+304)\n'
    code+=f'    (guard : decide ((state.x 9).toNat ≤ (state.x 13).toNat) = {str(guard).lower()})\n'
    if bytecond is not None:code+=f'    (hbyte : (byte state == 10) = {str(bytecond).lower()})\n'
    result='state.x 13+1' if advance else 'state.x 13'
    code+=f'    : PCs base {stop} {name}Plan state ∧ (Lower.execList (instructions {name}Plan) state).x 13 = {result} := by\n'
    code+=f'  have gb := guard\n  change decide ((state.x (⟨9,by decide⟩ : Fin 31)).toNat ≤ (state.x (⟨13,by decide⟩ : Fin 31)).toNat) = {str(guard).lower()} at gb\n'
    for k,i in enumerate(indices):
        remaining=','.join(f'({j},{side}{j})' for j in indices[k+1:])
        instructions=','.join(f'{side}{j}' for j in indices[k+1:])
        execution=f'(Arm64.exec {side}{i} {st(k)})'
        pcs=f'PCs base {stop} [{remaining}] {execution}'
        for j in reversed(range(k+1)):pcs=f'{st(j)}.pc = base+BitVec.ofNat 64 (4*{indices[j]}) ∧ ({pcs})'
        code+=f'  change ({pcs}) ∧ (Lower.execList [{instructions}] {execution}).x 13 = {result}\n  rw [e{k}]\n'
    for k,i in enumerate(indices):
        code+=f'  have xp{k} := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e{k}).symm\n'
        for p,f in [('fp','flags'),('pp','pc'),('mp','mem')]:code+=f'  have {p}{k} := (congrArg Arm64.State.{f} e{k}).symm\n'
        code+=f'  simp only [{side}{i},{FIELDS}] at xp{k} fp{k} pp{k} mp{k}\n'
    pcs=f'{st(n)}.pc = base+BitVec.ofNat 64 (4*{stop})'
    for j in reversed(range(n)):pcs=f'{st(j)}.pc = base+BitVec.ofNat 64 (4*{indices[j]}) ∧ ({pcs})'
    code+=f'  change ({pcs}) ∧ {st(n)}.x 13 = {result}\n'
    if bytecond is not None:code+=f'  have hb := hbyte\n  change ((state.mem.readLE ((state.mem.readLE (state.x 6+19616) 8)+state.x 13) 1).setWidth 64 == 10#64) = {str(bytecond).lower()} at hb\n'
    facts=','.join(f'{p}{k}' for k in reversed(range(n)) for p in ['xp','fp','pp','mp'])
    code+=f'  simp only [{facts},{FIELDS},cond0_bits,cond1_bits,cond2_bits,bne,gb'+(',hb' if bytecond is not None else '')+']\n'
    code+='  simp only [Bool.false_eq_true,Bool.true_eq_false,↓reduceIte,pc,BitVec.add_assoc]\n'
    code+="  repeat' constructor\n  all_goals first | rfl | (simp only [show ∀ x : Addr, (0 : Addr) ||| x = x from fun x => BitVec.zero_or]; rfl)\n\n"
    code+=f'theorem {name} (state : Arm64.State) (base : Addr) (pc : state.pc = base+304)\n'
    code+=f'    (guard : decide ((state.x 9).toNat ≤ (state.x 13).toNat) = {str(guard).lower()})\n'
    if bytecond is not None:code+=f'    (hbyte : (byte state == 10) = {str(bytecond).lower()})\n'
    code+=f'    : PCs base {stop} {name}Plan state ∧ (Lower.execList (instructions {name}Plan) state).x 13 = {result} := by\n'
    for k,i in enumerate(indices):code+=f'  let state{k+1} := Arm64.exec {side}{i} {st(k)}\n'
    code+=f'  exact {name}_aux state '+' '.join(st(k) for k in range(1,n+1))+' base '+' '.join('rfl' for _ in indices)+' pc guard'+(' hbyte' if bytecond is not None else '')+'\n'
    code+=f'#print axioms {name}\nend SShape.Split.Values.Scan\n'
    return code
for name,side,indices,stop,guard,bc,advance in [
    ('sourceOutside','s',list(range(76,80))+[87],91,True,None,False),
    ('sourceEnter','s',list(range(76,80)),80,False,None,False),
    ('sourceProbe','s',list(range(76,82)),82,False,None,False),
    ('sourceStop','s',list(range(76,88)),91,False,True,False),
    ('sourceMore','s',list(range(76,91)),76,False,False,True),
    ('targetOutside','t',[76,77],84,True,None,False),
    ('targetStop','t',list(range(76,82)),84,False,True,False),
    ('targetMore','t',list(range(76,84)),76,False,False,True)]:
    (DEST/(name[0].upper()+name[1:]+'.lean')).write_text(gen(name,side,indices,stop,guard,bc,advance))
