#!/usr/bin/env python3
"""Emit small stepwise proofs from the untrusted local path proposal.

@ref LLP 0002.003#34-producers — the resulting proof terms are kernel checked.
"""
import json
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[3]
DEST = Path(__file__).resolve().parent / 'SourceCases'
LOWER = [0, 48, 58, 65, 91, 95, 96, 97, 123]
UPPER = [48, 58, 65, 91, 95, 96, 97, 123, 2**64]
STARTS = [3362, 3390, 1844, 3934]
STOPS = [3376, 3413, 1867, 3967]
SOURCES = [12, 4, 12, 4]
DESTINATIONS = [0, 0, 0, 7]
FIELDS = '''cmp_imm_x,cmp_imm_flags,cmp_reg_x,cmp_reg_flags,select_x,select_flags,
    constant_x,constant_flags,orr_x,orr_flags,data_pc,STune.Checker.internal,
    branch_pc,cond_pc,compare_pc,branch_x,cond_x,compare_x,branch_flags,cond_flags,compare_flags,
    State.readX,BitVec.toNat_ofNat,BitVec.toNat_setWidth,Nat.reducePow,Nat.reduceMod,
    Fin.val_ofNat,Fin.val_zero,Fin.instOfNat,Fin.ofNat,Nat.reduceLT,Nat.reduceEqDiff,
    show (0 : Addr).toNat = 0 from rfl,show (1 : Addr).toNat = 1 from rfl,
    BitVec.zero_or,BitVec.reduceOr,BitVec.reduceBEq,
    show (0 : Fin 31).val = 0 from rfl,show (4 : Fin 31).val = 4 from rfl,
    show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (12 : Fin 31).val = 12 from rfl,
    ↓reduceDIte,↓reduceIte,Bool.false_eq_true,Bool.true_eq_false,Bool.false_beq,Bool.true_beq,
    Bool.not_true,Bool.not_false,decide_false,decide_true,beq_self_eq_true'''


def state(k):
    return 'state' if k == 0 else f'state{k}'


def generate(number, band, indices):
    name = f'source_{number}{band}'
    start, stop, src, dst = STARTS[number], STOPS[number], SOURCES[number], DESTINATIONS[number]
    result = int(band in ([3, 5, 7] if number == 0 else [1, 3, 5, 7]))
    code = f'''import SShape.Split.Values.SourcePlans
import SShape.Split.Values.SourceCode

-- @ref LLP 0002.003#34-producers — keep each intermediate machine abstract while checking the actual local path.
namespace SShape.Split.Values.MacroPaths
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm ProjectionAsm SourceCode
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [local irreducible] Arm64.exec

theorem {name}_aux (state : Arm64.State)
    ({' '.join(state(k) for k in range(1, len(indices)+1))} : Arm64.State) (base : Addr)
'''
    for k, idx in enumerate(indices):
        code += f'    (e{k} : Arm64.exec code_{idx} {state(k)} = {state(k+1)})\n'
    code += f'''    (pc : state.pc = base+{4*start}) (guard : Guard (state.x {src}) {band}) :
    PCs base {stop} p{number}{band} state ∧
      (Lower.execList (instructions p{number}{band}) state).x {dst} = {result} := by
  have bounds := guard
  change {LOWER[band]} ≤ (state.x (⟨{src},by decide⟩ : Fin 31)).toNat ∧
    (state.x (⟨{src},by decide⟩ : Fin 31)).toNat < {UPPER[band]} at bounds
'''
    cuts = []
    for t, tag, op in [(48, 'l', '<'), (57, 'h', '>'), (65, 'l', '<'), (90, 'h', '>'),
                       (95, 'e', '='), (97, 'l', '<'), (122, 'h', '>'),
                       (48, 'g', '<='), (65, 'g', '<='), (97, 'g', '<='),
                       (57, 'b', '=<'), (90, 'b', '=<'), (122, 'b', '=<')]:
        truth = {'<': LOWER[band] < t, '>': LOWER[band] > t, '=': LOWER[band] == t, '<=': t <= LOWER[band], '=<': LOWER[band] <= t}[op]
        expression = f'{t} ≤ (state.x (⟨{src},by decide⟩ : Fin 31)).toNat' if op == '<=' else f'(state.x (⟨{src},by decide⟩ : Fin 31)).toNat {"≤" if op == "=<" else op} {t}'
        hyp = f'h{t}{tag}'
        cuts.append(hyp)
        code += f'  have {hyp} : decide ({expression}) = {str(truth).lower()} := by simp only [decide_eq_true_eq,decide_eq_false_iff_not]; omega\n'
    for k, idx in enumerate(indices):
        remaining = ','.join(f'({i},code_{i})' for i in indices[k+1:])
        instructions = ','.join(f'code_{i}' for i in indices[k+1:])
        execution = f'(Arm64.exec code_{idx} {state(k)})'
        pcs = f'PCs base {stop} [{remaining}] {execution}'
        for j in reversed(range(k+1)):
            pcs = f'{state(j)}.pc = base+BitVec.ofNat 64 (4*{indices[j]}) ∧ ({pcs})'
        code += f'  change ({pcs}) ∧ (Lower.execList [{instructions}] {execution}).x {dst} = {result}\n'
        code += f'  rw [e{k}]\n'
    for k, idx in enumerate(indices):
        code += f'  have xp{k} := fun q : Fin 31 => (congrArg (fun s : Arm64.State => s.x q) e{k}).symm\n'
        code += f'  have fp{k} := (congrArg Arm64.State.flags e{k}).symm\n'
        code += f'  have pp{k} := (congrArg Arm64.State.pc e{k}).symm\n'
        code += f'  simp only [code_{idx},{FIELDS}] at xp{k} fp{k} pp{k}\n'
    pcs = f'{state(len(indices))}.pc = base+BitVec.ofNat 64 (4*{stop})'
    for j in reversed(range(len(indices))):
        pcs = f'{state(j)}.pc = base+BitVec.ofNat 64 (4*{indices[j]}) ∧ ({pcs})'
    code += f'  change ({pcs}) ∧ {state(len(indices))}.x {dst} = {result}\n'
    facts = [f'{prefix}{k}' for k in reversed(range(len(indices))) for prefix in ['xp', 'fp', 'pp']]
    code += '  simp only [' + ','.join(facts) + ',' + FIELDS + ',cond0_bits,cond1_bits,cond2_bits,cond3_bits,cond8_bits,cond9_bits,Asm.beq_nat,bne,' + ','.join(cuts) + ']\n'
    code += '  simp only [Bool.false_eq_true,Bool.true_eq_false,↓reduceIte,pc,BitVec.add_assoc]\n'
    code += "  repeat' constructor\n  all_goals rfl\n\n"
    code += f'''theorem {name} (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+{4*start}) (guard : Guard (state.x {src}) {band}) :
    PCs base {stop} p{number}{band} state ∧ (Lower.execList (instructions p{number}{band}) state).x {dst} = {result} := by
'''
    for k, idx in enumerate(indices):
        code += f'  let state{k+1} := Arm64.exec code_{idx} {state(k)}\n'
    code += f'  exact {name}_aux state ' + ' '.join(state(k) for k in range(1, len(indices)+1)) + ' base ' + ' '.join('rfl' for _ in indices) + ' pc guard\n'
    code += f'#print axioms {name}\nend SShape.Split.Values.MacroPaths\n'
    return code


def main():
    paths = json.loads((PACKAGE / 'raw/values/paths.json').read_text())
    DEST.mkdir(exist_ok=True)
    for number, group in enumerate(paths):
        for band, indices in enumerate(group):
            (DEST / f'B{number}{band}.lean').write_text(generate(number, band, indices))
        (DEST / f'G{number}.lean').write_text(''.join(
            f'import SShape.Split.Values.SourceCases.B{number}{band}\n' for band in range(9)))
    print('36 source-path proof modules proposed')


if __name__ == '__main__':
    main()
