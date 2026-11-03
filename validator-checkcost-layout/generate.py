#!/usr/bin/env python3
"""[observed] Generate proof-side tables and all block replacements from frozen sources."""
import re
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent
SOURCE = PACKAGE.parent / 'validator-layout/Layout/Dscan/SliceG'
DEST = PACKAGE / 'CheckCostLayout'
OLD = 'Layout.Dscan.SliceG'
NEW = 'CheckCostLayout.Blocks'
HEADER = '''\n-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
\n'''


def blocks():
    for path in sorted(SOURCE.glob('Blocks[0-9][0-9].lean')):
        source = path.read_text()
        output = 'import CheckCostLayout.Parameterized\n' + HEADER
        matches = list(re.finditer(r'theorem (block_\d+) (.*?) :=\n(.*?)(?=\ntheorem |\n#print|\nend )',
                                   source, re.S))
        for m in matches:
            name, statement, proof = m.groups()
            literal = re.search(r'searched_eq (⟨.*?⟩)', proof)[1]
            output += f'theorem {name}_decision : searchedAccepted {literal} = true :=\n'
            output += f'  (CheckCostLayout.Parameterized.frozen_eq {literal}).symm.trans (by decide +kernel)\n\n'
            proof = proof.replace('(by decide +kernel)', f'{name}_decision')
            output += f'theorem {name} {statement} :=\n{proof.strip()}\n\n'
            output += f'#print axioms {name}_decision\n#print axioms {name}\n\n'
        group = re.search(r'(theorem group_.*?)(?=\n#print|\nend )', source, re.S)[1]
        output += group + '\n\nend CheckCostLayout.Blocks\n'
        (DEST/path.name).write_text(output)
    source = (SOURCE/'Blocks.lean').read_text()
    body = source[source.index('theorem all_blocks'):].replace('end '+OLD, 'end '+NEW)
    imports = '\n'.join(f'import CheckCostLayout.Blocks{i:02d}' for i in range(30))
    (DEST/'Blocks.lean').write_text(imports+'\n'+HEADER+'open Layout.Dscan\n\n'+body)


def tree(values):
    if len(values) <= 8:
        return '.leaf ['+', '.join(values)+']'
    cut = len(values)//2
    return f'.node {cut} ({tree(values[:cut])})\n    ({tree(values[cut:])})'


def tables():
    source = (SOURCE/'Map.lean').read_text()
    values = {'blocks': re.findall(r'⟨\d+, \d+, \d+, \.\w+⟩', source.split('def order')[0])}
    for name in ['order', 'positions']:
        values[name] = re.findall(r'\d+', source.split(f'def {name} : Array Nat := #[')[1].split(']')[0])
    assert all(len(v) == 940 for v in values.values())
    for name, items in values.items():
        kind = 'Block' if name == 'blocks' else 'Nat'
        out = f'''import CheckCostLayout.Indexed

-- [inferred] Generated table; both validity and normative flattening are checked.
-- @ref LLP 0010.002#2-choices — keep the normative arrays untouched.
namespace CheckCostLayout.Tables
open Layout Layout.Dscan.SliceG CheckCostLayout.Indexed
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def {name}Table : Table {kind} := {tree(items)}

theorem {name}_valid : valid {name}Table = true := by decide +kernel
theorem {name}_flatten : flatten {name}Table = {name}.toList := by rfl
theorem {name}_lookup (i : Nat) : lookup {name}Table i = {name}[i]? :=
  lookup_array {name}Table {name} {name}_valid {name}_flatten i

#print axioms {name}_valid
#print axioms {name}_flatten
#print axioms {name}_lookup
end CheckCostLayout.Tables
'''
        (DEST/(name.title()+'Table.lean')).write_text(out)


def partitions():
    source = (SOURCE/'PartitionChecks.lean').read_text()
    source = source.replace('import Layout.Dscan.SliceG.Assemble',
                            'import CheckCostLayout.PartitionProofs')
    source = source.replace('namespace '+OLD,
        'namespace CheckCostLayout.Partitions\nopen Layout Layout.Dscan.SliceG CheckCostLayout.PartitionProofs')
    source = source.replace('end '+OLD, 'end CheckCostLayout.Partitions')
    for name in ['blocks_positive', 'order_positions', 'positions_order', 'new_chain']:
        source = re.sub(r'(theorem '+name+r'\b.*? :=) by\n  decide \+kernel',
                        r'\1\n  '+name+'_decision', source, flags=re.S)
    (DEST/'Partitions.lean').write_text(source)


if __name__ == '__main__':
    blocks()
    tables()
    partitions()
