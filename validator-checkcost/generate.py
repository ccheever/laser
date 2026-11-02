#!/usr/bin/env python3
"""[observed] Copy theorem statements verbatim; change only namespaces and proofs."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PKG = ROOT / 'validator-checkcost'
OUT = PKG / 'CheckCost/Lz4'
records = []


def statements(module):
    source = (ROOT / 'validator-lz4w' / (module.replace('.', '/') + '.lean')).read_text()
    return {m[1]: m[2] for m in re.finditer(
        r'(?:private )?theorem (\w+)([\s\S]*?)\s*:=', source)}


def emit(variant, family, module, namespace, names, proof):
    copied = statements(module)
    ns = f'CheckCost.Lz4.{variant}.{family}'
    imports = ['CheckCost.Lz4.' + ('Tree' if variant == 'TreeFacts' else 'Table'), module]
    text = '\n'.join('import ' + m for m in imports)
    text += f'''\n\n/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace {ns}
open Validator Arm64 Lz4W {namespace}
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false
\n'''
    for name in names:
        statement = copied[name]
        text += f'theorem {name}{statement} := by\n{proof(name)}\n\n#print axioms {name}\n\n'
        old = namespace + '.' + name
        if name == 'pwords_checked':
            old = '_private.Lz4W.Paths.PWords.0.Lz4W.Paths.P.pwords_checked'
        records.append(dict(family=family, variant=variant, original=old,
                            new=ns + '.' + name, module=module, statement=statement))
    text += f'end {ns}\n'
    path = OUT / (variant + family + '.lean')
    assert len(text.splitlines()) < 1500
    path.write_text(text)


for variant, bridge in [('ArrayFacts', 'array_lookup_eq'), ('TreeFacts', 'lookup_eq')]:
    direct = lambda _: f'  rw [{bridge}]\n  rfl'
    emit(variant, 'EWords', 'Lz4W.Paths.EWords', 'Lz4W.Paths.E',
         [n for n in statements('Lz4W.Paths.EWords') if re.fullmatch(r'word\d+', n)], direct)
    emit(variant, 'LWords', 'Lz4W.Paths.LWords', 'Lz4W.Paths.L',
         [n for n in statements('Lz4W.Paths.LWords') if n.startswith('word_') and n != 'word_of_decode'],
         lambda _: f'  unfold word\n  rw [{bridge}]\n  rfl')
    emit(variant, 'OWords', 'Lz4W.Paths.OWords', 'Lz4W.Paths.O',
         [n for n in statements('Lz4W.Paths.OWords') if n.endswith('_listed')],
         lambda _: f'  unfold listed\n  simp only [{bridge}]\n  decide')
    emit(variant, 'PWords', 'Lz4W.Paths.PWords', 'Lz4W.Paths.P', ['pwords_checked'],
         lambda _: f'  simp only [{bridge}]\n  decide')
    emit(variant, 'RWords', 'Lz4W.Paths.RWords', 'Lz4W.Paths.R',
         [n for n in statements('Lz4W.Paths.RWords') if n.endswith('_word')], direct)
    emit(variant, 'SInstructions', 'Lz4W.Paths.SInstructions', 'Lz4W.Paths.S',
         [n for n in statements('Lz4W.Paths.SInstructions') if n.startswith('instr_') and n != 'instr_spec'],
         lambda _: f'  unfold instr\n  rw [{bridge}]\n  rfl')
    emit(variant, 'Refusal', 'Lz4W.Machine.Refusal', 'Lz4W.Machine',
         ['fail_word', 'fail_ret_word'], direct)
    emit(variant, 'RFinal', 'Lz4W.Paths.RFinal', 'Lz4W.Paths.R',
         ['success_word', 'success_ret_word'], direct)
    emit(variant, 'TMachine', 'Lz4W.Paths.TMachine', 'Lz4W.Paths.T', ['ops_word'],
         lambda _: f'  simp only [{bridge}]\n  decide')
    emit(variant, 'WMachine', 'Lz4W.Paths.WMachine', 'Lz4W.Paths.W', ['code_word'],
         lambda _: f'''  rw [{bridge}]
  simp only [words, List.mem_cons, List.not_mem_nil, or_false] at hj
  rcases hj with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
    rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl''')

    emit(variant, 'XTrace', 'Lz4W.Paths.XTrace', 'Lz4W.Paths.X', ['xInstr_word'],
         lambda _: f'''  rw [{bridge}]
  simp only [xWords, List.mem_cons, List.mem_singleton, List.not_mem_nil, or_false] at h
  rcases h with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl |
    rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl''')

# [observed] Whole-image properties use the same literal list in either representation.
emit('ArrayFacts', 'Image', 'Lz4W.Image', 'Lz4W.Image', ['decodes', 'size_instructions'],
     lambda name: '  rw [← table_eq]\n' + ('  exact decoded_eq' if name == 'decodes' else '  rfl'))
for family, module, ns, name in [
    ('Static', 'Lz4W.Footprint', 'Lz4W', 'image_static'),
    ('Footprint', 'Lz4W.Machine.Dependence', 'Lz4W.Machine', 'image_footprint_form'),
    ('ABI', 'Lz4W.Machine.ABI', 'Lz4W.Machine', 'image_formABI')]:
    emit('ArrayFacts', family, module, ns, [name], lambda _: '  rw [← table_eq]\n  decide')

(PKG / 'facts.json').write_text('[\n' + ',\n'.join(json.dumps(r) for r in records) + '\n]\n')
modules = sorted({f'CheckCost.Lz4.{r["variant"]}{r["family"]}' for r in records})
(PKG / 'CheckCost.lean').write_text('\n'.join('import ' + m for m in modules) + '\n')
print(json.dumps({'pairs': len(records), 'unique_originals': len({r['original'] for r in records}),
                  'modules': len(modules)}))

# [observed] Audit printed names so private numeric name components round-trip exactly.
audit = "import CheckCost\nimport Lean\n\nopen Lean Meta\nset_option maxRecDepth 32768\nset_option maxHeartbeats 16000000\n\n"
audit += "-- [observed] Exact expression comparison includes every binder and constant.\n"
audit += "run_meta do\n  let mut constants : Std.HashMap String ConstantInfo := {}\n"
audit += "  for (n, ci) in (← getEnv).constants.map₁.toList do\n    constants := constants.insert n.toString ci\n"
for r in records:
    audit += f'  unless (constants["{r["original"]}"]!).type == (constants["{r["new"]}"]!).type do\n'
    audit += f'    throwError "statement differs: {r["new"]}"\n'
audit += f'  logInfo "exact statement expression matches: {len(records)}"\n'
(OUT / 'Audit.lean').write_text(audit)
