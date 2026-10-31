#!/usr/bin/env python3
"""[inferred] Propose literal scalar letter-path proofs.
Adapted from the existing layer-4 stepwise proof generator. Every proposed
instruction, path and universal state equation is independently kernel checked.
@ref LLP 0002.003#34-producers — keep intermediate states abstract.
"""
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEST = HERE / "AlphaCases"
LOWER = [0, 48, 58, 65, 91, 95, 96, 97, 123]
UPPER = [48, 58, 65, 91, 95, 96, 97, 123, 2**64]
FIELDS = '''cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,SShape.Split.Values.Scan.eor_x,SShape.Split.Values.Scan.eor_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,BitVec.reduceXOr,
    show (0 : Fin 31).val = 0 from rfl,show (1 : Fin 31).val = 1 from rfl,
    show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (13 : Fin 31).val = 13 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true'''


def path(kind, band):
    n = LOWER[band]
    if kind == "H":
        if n < 65:
            return [1870,1871,1872,1874,1875,1876,1877,1879,1880,1881],1889
        if n <= 90:
            return [1870,1871,1872,1873,1874,1879,1880,1883,1885],1886
        if n < 97:
            return [1870,1871,1872,1873,1874,1875,1876,1877,1879,1880,1881],1889
        if n <= 122:
            return [1870,1871,1872,1873,1874,1875,1876,1877,1878,1879,1880,1883,1885],1886
        return [1870,1871,1872,1873,1874,1875,1876,1877,1878,1879,1880,1881],1889
    if n < 65:
        return [2178,2179,2180,2184,2186,2187,2188,2192,2193,2194],2195
    if n <= 90:
        return [2178,2179,2180,2181,2182,2183,2184,2185,2192,2193,2194],2199
    if n < 97:
        return [2178,2179,2180,2181,2182,2183,2184,2186,2187,2188,2192,2193,2194],2195
    if n <= 122:
        return [2178,2179,2180,2181,2182,2183,2184,2186,2187,2188,2189,2190,2191,2192,2193,2194],2199
    return [2178,2179,2180,2181,2182,2183,2184,2186,2187,2188,2189,2190,2191,2192,2193,2194],2195


def state(k):
    return "state" if k == 0 else f"state{k}"


def generate(kind, band):
    indices, stop = path(kind,band)
    start,src,dst = (1870,13,1) if kind == "H" else (2178,3,4)
    result = 1 if kind == "H" or band not in [3,7] else 0
    name = f"case_{kind}{band}"
    code = f'''import SDscan.Split.HelperIdent.AlphaPlans

/-! [inferred] Actual scalar path with abstract intermediate machine states.
-- @ref LLP 0002.003#34-producers — kernel check each proposed path.
-/
namespace SDscan.Split.HelperIdent.Alpha
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
open SShape.Split.Values SShape.Split.Values.Asm SShape.Split.Values.ProjectionAsm SShape.Split.Values.MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local irreducible] Arm64.exec

theorem {name}_aux (state : Arm64.State)
    ({' '.join(state(k) for k in range(1,len(indices)+1))} : Arm64.State) (base : Addr)
'''
    for k,i in enumerate(indices):code+=f'    (e{k} : Arm64.exec code_{i} {state(k)} = {state(k+1)})\n'
    code+=f'''    (pc : state.pc = base+{4*start}) (guard : Guard (state.x {src}) {band}) :
    PCs base {stop} p{kind}{band} state ∧
      (Lower.execList (instructions p{kind}{band}) state).x {dst} = {result} := by
  have bounds := guard
  change {LOWER[band]} ≤ (state.x (⟨{src},by decide⟩ : Fin 31)).toNat ∧
    (state.x (⟨{src},by decide⟩ : Fin 31)).toNat < {UPPER[band]} at bounds
'''
    cuts=[]
    for t in [65,90,97,122]:
        lo,hi=LOWER[band],UPPER[band]
        candidates=[('lt',f'(state.x (⟨{src},by decide⟩ : Fin 31)).toNat < {t}',lo<t,hi<=t or lo>=t),
                    ('le',f'(state.x (⟨{src},by decide⟩ : Fin 31)).toNat ≤ {t}',lo<=t,hi<=t+1 or lo>t),
                    ('ge',f'{t} ≤ (state.x (⟨{src},by decide⟩ : Fin 31)).toNat',t<=lo,lo>=t or hi<=t),
                    ('gt',f'{t} < (state.x (⟨{src},by decide⟩ : Fin 31)).toNat',t<lo,lo>t or hi<=t+1)]
        for tag,expression,truth,uniform in candidates:
            if not uniform:
                continue
            cut=f'h{t}{tag}';cuts.append(cut)
            code+=f'  have {cut} : decide ({expression}) = {str(truth).lower()} := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega\n'
    for k,i in enumerate(indices):
        remaining=','.join(f'({j},code_{j})'for j in indices[k+1:]);instrs=','.join(f'code_{j}'for j in indices[k+1:]);execution=f'(Arm64.exec code_{i} {state(k)})'
        pcs=f'PCs base {stop} [{remaining}] {execution}'
        for j in reversed(range(k+1)):pcs=f'{state(j)}.pc = base+BitVec.ofNat 64 (4*{indices[j]}) ∧ ({pcs})'
        code+=f'  change ({pcs}) ∧ (Lower.execList [{instrs}] {execution}).x {dst} = {result}\n  rw [e{k}]\n'
    for k,i in enumerate(indices):
        code+=f'  have xp{k} := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e{k}).symm\n'
        code+=f'  have fp{k} := (congrArg Arm64.State.flags e{k}).symm\n  have pp{k} := (congrArg Arm64.State.pc e{k}).symm\n'
        code+=f'  simp only [code_{i},{FIELDS}] at xp{k} fp{k} pp{k}\n'
    pcs=f'{state(len(indices))}.pc = base+BitVec.ofNat 64 (4*{stop})'
    for j in reversed(range(len(indices))):pcs=f'{state(j)}.pc = base+BitVec.ofNat 64 (4*{indices[j]}) ∧ ({pcs})'
    code+=f'  change ({pcs}) ∧ {state(len(indices))}.x {dst} = {result}\n'
    facts=[f'{p}{k}'for k in reversed(range(len(indices)))for p in ['xp','fp','pp']]
    code+='  simp only ['+','.join(facts)+','+FIELDS+',cond0_bits,cond1_bits,cond2_bits,cond3_bits,cond8_bits,cond9_bits,Asm.beq_nat,bne,'+','.join(cuts)+']\n'
    code+='  simp only [Bool.false_eq_true,Bool.true_eq_false,↓reduceIte,pc,BitVec.add_assoc]\n  repeat\' constructor\n  all_goals rfl\n\n'
    code+=f'''theorem {name} (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+{4*start}) (guard : Guard (state.x {src}) {band}) :
    PCs base {stop} p{kind}{band} state ∧ (Lower.execList (instructions p{kind}{band}) state).x {dst} = {result} := by
'''
    for k,i in enumerate(indices):code+=f'  let state{k+1} := Arm64.exec code_{i} {state(k)}\n'
    code+=f'  exact {name}_aux state '+' '.join(state(k) for k in range(1,len(indices)+1))+' base '+' '.join('rfl'for _ in indices)+' pc guard\n'
    code+=f'#print axioms {name}\nend SDscan.Split.HelperIdent.Alpha\n'
    return code


def main():
    DEST.mkdir(exist_ok=True)
    allindices=sorted({i for kind in ['H','G'] for b in range(9) for i in path(kind,b)[0]})
    plans=['import SDscan.Split.HelperIdent.ScalarCode','','/-! [observed] Untrusted literal scalar letter plans with independently checked source pins. -/','namespace SDscan.Split.HelperIdent.Alpha','open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1','open SShape.Split.Values.MacroPaths','set_option maxRecDepth 1000000','set_option maxHeartbeats 0','set_option Elab.async false','local instance : Inhabited Instr := ⟨.branch false 0⟩','']
    for i in allindices:plans.append(f'def code_{i} : Instr := one_target_instruction% {i}')
    for kind in ['H','G']:
        for b in range(9):
            indices,_=path(kind,b);plans.append(f'def p{kind}{b} : Plan := ['+','.join(f'({i},code_{i})'for i in indices)+']')
    plans+=['','def valid (p : Plan) : Bool := p.all (fun item => decide (item.1 < 4359 ∧ SShape.Certificate.target item.1 = item.2))']
    for kind in ['H','G']:
        for b in range(9):plans.append(f'theorem valid_{kind}{b} : valid p{kind}{b} = true := by decide +kernel')
    plans+=['','end SDscan.Split.HelperIdent.Alpha',''];(HERE/'AlphaPlans.lean').write_text('\n'.join(plans))
    for kind in ['H','G']:
        for b in range(9):(DEST/f'{kind}{b}.lean').write_text(generate(kind,b))
        (DEST/f'{kind}.lean').write_text(''.join(f'import SDscan.Split.HelperIdent.AlphaCases.{kind}{b}\n'for b in range(9)))
    print('18 scalar letter path modules proposed')


if __name__=='__main__':main()
