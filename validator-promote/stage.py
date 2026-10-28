#!/usr/bin/env python3
"""Write bounded proof commands; all candidate bulk data remains under raw/.

@ref LLP 0002.003#34-producers — stage kernel checks without trusting native proof evaluation.
"""
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent


def generate():
    count = 141
    output = ['import SPromote.Static', '',
        '-- @ref LLP 0002.003#118-s4-the-route — bounded kernel checks of the proposed live-placement instance.',
        'namespace SPromote.BatchFacts', 'open Static',
        'set_option maxRecDepth 1000000', 'set_option maxHeartbeats 0',
        'set_option Elab.async false', '',
        'theorem block_count : blocks.size = 141 := by decide +kernel', '']
    for block in range(count):
        output.append(f'theorem block{block:03} : blockCheck (blocks[{block}]\'(by decide +kernel)) = true := by decide +kernel')
    output += ['',
        'theorem source_chunks_eq : sourceCode.toList = blocks.toList.flatMap (fun block => block.code.toList) := by snapshot_rfl',
        'theorem row_chunks_eq : rows.toList = blocks.toList.flatMap (fun block => block.rows.toList) := by snapshot_rfl',
        'end SPromote.BatchFacts', '']
    (PACKAGE / 'SPromote/BatchFacts.lean').write_text('\n'.join(output))
    output = ['import SPromote.BatchFacts', '',
        '-- @ref LLP 0002.003#118-s4-the-route — collect every bounded kernel-checked block without rerunning the data computations.',
        'namespace SPromote.BatchChecks', 'open Static BatchFacts',
        'set_option maxRecDepth 1000000', 'set_option maxHeartbeats 0',
        'set_option Elab.async false', '',
        'theorem all_blocks_checked : blocks.all blockCheck = true := by',
        '  apply Array.all_eq_true.mpr', '  intro index bound',
        '  have limit : index < 141 := by simpa only [block_count] using bound',
        '  match index with']
    for block in range(count):
        output.append(f'  | {block} => exact block{block:03}')
    output += ['  | rest+141 => omega', '',
        '#print axioms all_blocks_checked', 'end SPromote.BatchChecks', '']
    (PACKAGE / 'SPromote/BatchChecks.lean').write_text('\n'.join(output))
    output = ['import SPromote.Abstract', '',
        '-- @ref LLP 0002.003#118-s4-the-route — bounded kernel checks of definedness and constant-flow proposals.',
        'namespace SPromote.AbstractFacts',
        'set_option maxRecDepth 1000000', 'set_option maxHeartbeats 0',
        'set_option Elab.async false', '',
        'theorem source_block_count : Static.blocks.size = 141 := by decide +kernel',
        'theorem fact_block_count : Abstract.factBlocks.size = 141 := by decide +kernel',
        'theorem entries_checked : Abstract.entryCheck = true := by decide +kernel',
        'theorem calls_checked : Abstract.callEntryCheck = true := by decide +kernel', '']
    for block in range(count):
        output.append(f'theorem block{block:03} : Abstract.blockCheck {block} = true := by decide +kernel')
    output += ['', 'end SPromote.AbstractFacts', '']
    (PACKAGE / 'SPromote/AbstractFacts.lean').write_text('\n'.join(output))
    output = ['import SPromote.AbstractFacts', '',
        '-- @ref LLP 0002.003#118-s4-the-route — collect bounded initialized-read and CFG-flow checks.',
        'namespace SPromote.AbstractChecks', 'open AbstractFacts',
        'set_option maxRecDepth 1000000', 'set_option maxHeartbeats 0',
        'set_option Elab.async false', '',
        'theorem all_blocks_checked : (Array.range Static.blocks.size).all Abstract.blockCheck = true := by',
        '  apply Array.all_eq_true.mpr', '  intro index bound',
        '  have limit : index < 141 := by simpa only [Array.size_range,source_block_count] using bound',
        '  simp only [Array.getElem_range]', '  match index with']
    for block in range(count):
        output.append(f'  | {block} => exact block{block:03}')
    output += ['  | rest+141 => omega', '', '#print axioms all_blocks_checked',
        'end SPromote.AbstractChecks', '']
    (PACKAGE / 'SPromote/AbstractChecks.lean').write_text('\n'.join(output))
    print(f'generated {count} bounded checker proofs')


if __name__ == '__main__':
    generate()
