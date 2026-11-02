#!/usr/bin/env python3
"""[observed] Turn the untrusted decoded export into two kernel-checked candidates."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'validator-checkcost/CheckCost/Lz4'
text = (ROOT / 'raw/ck1a/decoded.txt').read_text()
items = re.split(r'\n(?=Validator.Arm64.Instr\.)', text)
items = [' '.join(x.split()).replace('Validator.Arm64.', '') for x in items]
assert len(items) == 250
header = '''import Lz4W.Image

/-! [observed] Literal candidate exported from the image; equality is kernel checked.
-- @ref LLP 0010.002#3-stages — decode-once sibling experiment.
-/
namespace CheckCost.Lz4
open Validator Arm64
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000

'''
table = header + 'def table : Array Instr := #[\n'
table += ',\n'.join('  ' + x for x in items) + '\n]\n\n'
table += '''theorem decoded_eq : Lz4W.Image.words.map Arm64.decode = table.toList.map some := by decide

theorem table_eq : table.toList = Lz4W.Image.instructions := by
  have h := congrArg (List.filterMap id) decoded_eq
  simpa only [List.filterMap_map, Function.comp_def, id_eq, List.filterMap_some,
    Lz4W.Image.instructions] using h.symm

theorem array_lookup_eq (n : Nat) : Lz4W.Image.instructions[n]? = table[n]? := by
  rw [← table_eq, Array.getElem?_toList]

#print axioms decoded_eq
#print axioms table_eq
#print axioms array_lookup_eq
end CheckCost.Lz4
'''
(OUT / 'Table.lean').write_text(table)


def tree(lo, hi, indent):
    if hi - lo == 1:
        return items[lo]
    mid = (lo + hi) // 2
    return (f'if n < {mid} then\n{indent}  ' + tree(lo, mid, indent + '  ') +
            f'\n{indent}else\n{indent}  ' + tree(mid, hi, indent + '  '))


text = '''import CheckCost.Lz4.Table

namespace CheckCost.Lz4
open Validator Arm64
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000

-- [inferred] Balanced numeric comparisons bound lookup to eight decisions.
def lookup (n : Nat) : Option Instr :=
  if n < 250 then some (''' + tree(0, 250, '    ') + ''') else none

theorem tree_array : ∀ n : Fin 250, table.toList[n.val]? = lookup n.val := by decide

theorem lookup_eq (n : Nat) : Lz4W.Image.instructions[n]? = lookup n := by
  rw [← table_eq]
  by_cases h : n < 250
  · exact tree_array ⟨n, h⟩
  · have hn : table.toList.length ≤ n := by change 250 ≤ n; omega
    rw [List.getElem?_eq_none hn]
    simp only [lookup, if_neg h]

#print axioms tree_array
#print axioms lookup_eq
end CheckCost.Lz4
'''
(OUT / 'Tree.lean').write_text(text)
