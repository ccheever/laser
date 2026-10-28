#!/usr/bin/env python3
"""Write bounded proof commands; all candidate bulk data remains under raw/.

@ref LLP 0002.003#34-producers — stage kernel checks without trusting native proof evaluation.
"""
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent


def prefix_family():
    header = ['-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — assemble bounded checked decoders.',
        'set_option maxRecDepth 1000000', 'set_option maxHeartbeats 0',
        'set_option Elab.async false', '']
    facts = ['import SPromote.DecodeFacts', 'import SPromote.DecodeSound', '',
        'namespace SPromote.PrefixBlocks',
        'open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Target DecodeSound', *header]
    for block in range(141):
        words = f'(bundle.words[{block}]\'(by decide +kernel))'
        code = f'(bundle.code[{block}]\'(by decide +kernel))'
        facts += [f'theorem block{block:03} : decodePrefix {words}.toList {code}.toList :=',
            f'  array_block {words} {code} (by decide +kernel) DecodeFacts.block{block:03}', '']
    facts += ['end SPromote.PrefixBlocks', '']
    (PACKAGE/'SPromote/PrefixBlocks.lean').write_text('\n'.join(facts))
    joins = ['import SPromote.PrefixBlocks', '', 'namespace SPromote.PrefixAssembly',
        'open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Target DecodeSound PrefixBlocks', *header,
        'theorem from140 : decodePrefix (tail bundle.words 140) (tail bundle.code 140) := by',
        '  rw [tail_cons bundle.words 140 (by decide +kernel),tail_cons bundle.code 140 (by decide +kernel)]',
        '  have empty : tail bundle.code 141 = [] := by decide +kernel',
        '  rw [empty,List.append_nil]',
        '  exact decodePrefix_append _ _ _ block140', '']
    for block in reversed(range(140)):
        joins += [f'theorem from{block:03} : decodePrefix (tail bundle.words {block}) (tail bundle.code {block}) :=',
            f'  join bundle.words bundle.code {block} (by decide +kernel) (by decide +kernel)',
            f'    (by decide +kernel) block{block:03} from{block+1:03}', '']
    joins += ['theorem image_decodePrefix : decodePrefix promotedImage.words promotedImage.intentions := from000',
        '', '#print axioms image_decodePrefix', 'end SPromote.PrefixAssembly', '']
    (PACKAGE/'SPromote/PrefixAssembly.lean').write_text('\n'.join(joins))


def indexed_family(name, source, size, predicate, extras=(), count=141):
    facts = [f'import {source}', '',
        '-- @ref LLP 0002.003#118-s4-the-route — bounded kernel checks of the exact promotion certificate.',
        f'namespace SPromote.{name}Facts', 'set_option maxRecDepth 1000000',
        'set_option maxHeartbeats 0', 'set_option Elab.async false', '',
        f'theorem block_count : {size} = {count} := by decide +kernel', *extras, '']
    for block in range(count):
        facts.append(f'theorem block{block:03} : {predicate} {block} = true := by decide +kernel')
    facts += ['', f'end SPromote.{name}Facts', '']
    (PACKAGE / f'SPromote/{name}Facts.lean').write_text('\n'.join(facts))
    checks = [f'import SPromote.{name}Facts', '',
        '-- @ref LLP 0002.003#118-s4-the-route — collect every bounded certificate block.',
        f'namespace SPromote.{name}Checks', f'open {name}Facts',
        'set_option maxRecDepth 1000000', 'set_option maxHeartbeats 0',
        'set_option Elab.async false', '',
        f'theorem all_blocks_checked : (Array.range {size}).all {predicate} = true := by',
        '  apply Array.all_eq_true.mpr', '  intro index bound',
        f'  have limit : index < {count} := by simpa only [Array.size_range,block_count] using bound',
        '  simp only [Array.getElem_range]', '  match index with']
    for block in range(count):
        checks.append(f'  | {block} => exact block{block:03}')
    checks += [f'  | rest+{count} => omega', '', '#print axioms all_blocks_checked',
        f'end SPromote.{name}Checks', '']
    (PACKAGE / f'SPromote/{name}Checks.lean').write_text('\n'.join(checks))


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
    indexed_family('Decode', 'SPromote.Target', 'Target.bundle.code.size', 'Target.decodeBlock', [
        'theorem word_count : promotedImage.words.length = 9063 := by decide +kernel',
        'theorem instruction_count : promotedImage.intentions.length = 8985 := by decide +kernel'])
    indexed_family('Rewrite', 'SPromote.TargetCheck', 'Static.blocks.size', 'TargetCheck.blockCheck', [
        'theorem calls_checked : TargetCheck.callsWellFormed = true := by decide +kernel',
        'theorem colors_checked : TargetCheck.colorsAllowed = true := by decide +kernel',
        'theorem resumes_checked : TargetCheck.resumes = true := by decide +kernel',
        'theorem initial_point : Target.point 0 = 0 := by decide +kernel',
        'theorem final_point : Target.point 8967 = 8985 := by decide +kernel'])
    indexed_family('Source', 'SPromote.SourceShape', 'Static.blocks.size', 'SourceShape.blockCheck', [
        'theorem entries_checked : SourceShape.entryShape = true := by decide +kernel'])
    indexed_family('Context', 'SPromote.Context', 'Context.blocks.size', 'Context.blockCheck', [
        'theorem frames_checked : Context.frameCheck = true := by decide +kernel',
        'theorem context_count : Context.frames.size = 22 := by decide +kernel'], count=135)
    indexed_family('Link', 'SPromote.Links', 'Links.blocks.size', 'Links.blockCheck', [
        'theorem initial_checked : Links.initialCheck = true := by decide +kernel'], count=135)
    indexed_family('Origin', 'SPromote.OriginShape', 'Links.blocks.size', 'OriginShape.blockCheck', count=135)
    indexed_family('Forms', 'SPromote.Forms', 'Static.blocks.size', 'Forms.blockCheck')
    prefix_family()
    print(f'generated {count} bounded checker proofs')


if __name__ == '__main__':
    generate()
