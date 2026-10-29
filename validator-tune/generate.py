#!/usr/bin/env python3
"""Generate bounded proof scripts, without embedding image or certificate data.

@ref LLP 0002.003#34-producers — kernel reduction checks every generated goal.
"""
from pathlib import Path
import json


def header(imports, namespace):
    return '\n'.join('import '+x for x in imports)+f'''

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace {namespace}
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
'''


def main():
    package = Path(__file__).resolve().parent
    count = json.loads((package / 'raw/tune/tuned-image.json').read_text())['codeWords']
    chunks = (count+63)//64
    out = header(['STune.Image','SPromote.DecodeSound'],'STune.DecodeFacts')
    out += f'''theorem word_count : tunedImage.words.length = 6105 := by decide +kernel
theorem instruction_count : tunedImage.intentions.length = {count} := by decide +kernel
'''
    for i in range(chunks):
        out += f'''theorem block{i:03} : decodePrefix
    (bundle.words[{i}]'(by decide +kernel)).toList
    (bundle.code[{i}]'(by decide +kernel)).toList := by
  apply SPromote.DecodeSound.array_block
  · decide +kernel
  · decide +kernel
'''
    out += 'end STune.DecodeFacts\n'
    (package / 'STune/DecodeFacts.lean').write_text(out)
    out = header(['STune.DecodeFacts'],'STune.DecodeAssembly')
    out += 'open SPromote.DecodeSound\n'
    out += f'''theorem tail{chunks:03} : decodePrefix (tail bundle.words {chunks}) (tail bundle.code {chunks}) := by
  change decodePrefix _ []
  trivial
'''
    for i in reversed(range(chunks)):
        if i == chunks-1:
            # The last code chunk is partial; remaining words in this word
            # chunk are padding, so append a decodePrefix to empty intentions.
            out += f'''theorem tail{i:03} : decodePrefix (tail bundle.words {i}) (tail bundle.code {i}) := by
  rw [tail_cons bundle.words {i} (by decide +kernel),tail_cons bundle.code {i} (by decide +kernel)]
  change decodePrefix _ ((bundle.code[{i}]'(by decide +kernel)).toList ++ [])
  simpa only [List.append_nil] using
    decodePrefix_append (bundle.words[{i}]'(by decide +kernel)).toList
      (tail bundle.words {i+1}) (bundle.code[{i}]'(by decide +kernel)).toList DecodeFacts.block{i:03}
'''
        else:
            out += f'''theorem tail{i:03} : decodePrefix (tail bundle.words {i}) (tail bundle.code {i}) :=
  join bundle.words bundle.code {i} (by decide +kernel) (by decide +kernel)
    (by decide +kernel) DecodeFacts.block{i:03} tail{i+1:03}
'''
    out += '''theorem image_decodePrefix : decodePrefix tunedImage.words tunedImage.intentions := tail000
end STune.DecodeAssembly
'''
    (package / 'STune/DecodeAssembly.lean').write_text(out)


def checker_facts():
    package = Path(__file__).resolve().parent
    directory = package / 'STune/Checks'
    directory.mkdir(exist_ok=True)
    for group in range(12):
        out = header(['STune.Checker'],f'STune.Checks.G{group:02}')
        for chunk in range(group*8,min(95,(group+1)*8)):
            out += f'theorem chunk{chunk:03} : Checker.chunk {chunk} = true := by decide +kernel\n'
        out += f'end STune.Checks.G{group:02}\n'
        (directory / f'G{group:02}.lean').write_text(out)
    out = header([f'STune.Checks.G{i:02}' for i in range(12)],'STune.Checks')
    out += 'theorem chunks : (Array.range 95).all Checker.chunk = true := by\n'
    out += '  apply Array.all_eq_true.mpr\n  intro index bound\n'
    out += '  have limit : index < 95 := by simpa only [Array.size_range] using bound\n'
    out += '  simp only [Array.getElem_range]\n  match index with\n'
    for i in range(95):
        out += f'  | {i} => exact G{i//8:02}.chunk{i:03}\n'
    out += '  | rest+95 => omega\nend STune.Checks\n'
    (package / 'STune/Checks.lean').write_text(out)


def value_facts():
    package = Path(__file__).resolve().parent
    directory = package / 'STune/ValueChecks'
    directory.mkdir(exist_ok=True)
    for group in range(8):
        out = header(['STune.Symbolic'],f'STune.ValueChecks.G{group:02}')
        for chunk in range(group*8,min(61,(group+1)*8)):
            out += f'theorem chunk{chunk:03} : Symbolic.chunk {chunk} = true := by decide +kernel\n'
        out += f'end STune.ValueChecks.G{group:02}\n'
        (directory / f'G{group:02}.lean').write_text(out)
    out = header([f'STune.ValueChecks.G{i:02}' for i in range(8)],'STune.ValueChecks')
    out += 'theorem chunks : (Array.range 61).all Symbolic.chunk = true := by\n'
    out += '  apply Array.all_eq_true.mpr\n  intro index bound\n'
    out += '  have limit : index < 61 := by simpa only [Array.size_range] using bound\n'
    out += '  simp only [Array.getElem_range]\n  match index with\n'
    for i in range(61):
        out += f'  | {i} => exact G{i//8:02}.chunk{i:03}\n'
    out += '  | rest+61 => omega\nend STune.ValueChecks\n'
    (package / 'STune/ValueChecks.lean').write_text(out)


if __name__ == '__main__':
    main()
    checker_facts()
    value_facts()
