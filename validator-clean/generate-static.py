from pathlib import Path
p=Path('SClean')
header='-- @ref LLP 0002.003#34-producers — bounded kernel checks, not producer assertions.\nset_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n'
# Bounded full decoder certificates and generic prefix composition are reused.
s='import SClean.Image\nimport SPromote.DecodeSound\n\nnamespace SClean.DecodeFacts\nopen Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc SPromote.DecodeSound\n'+header
s+='theorem word_count : cleanImage.words.length = 6105 := by decide +kernel\n'
s+='theorem instruction_count : cleanImage.intentions.length = 6027 := by decide +kernel\n'
for i in range(95):
 s+=f'theorem block{i:03} : decodePrefix (bundle.words[{i}]\'(by decide +kernel)).toList (bundle.code[{i}]\'(by decide +kernel)).toList := by\n  apply array_block\n  · decide +kernel\n  · decide +kernel\n\n'
s+='end SClean.DecodeFacts\n'
(p/'DecodeFacts.lean').write_text(s)
s='import SClean.DecodeFacts\n\nnamespace SClean.DecodeAssembly\nopen Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc SPromote.DecodeSound DecodeFacts\n'+header
s+='theorem from094 : decodePrefix (tail bundle.words 94) (tail bundle.code 94) := by\n  rw [tail_cons bundle.words 94 (by decide +kernel),tail_cons bundle.code 94 (by decide +kernel)]\n  have empty : tail bundle.code 95 = [] := by decide +kernel\n  rw [empty,List.append_nil]\n  exact decodePrefix_append _ _ _ block094\n\n'
for i in reversed(range(94)):
 s+=f'theorem from{i:03} : decodePrefix (tail bundle.words {i}) (tail bundle.code {i}) :=\n  join bundle.words bundle.code {i} (by decide +kernel) (by decide +kernel) (by decide +kernel) block{i:03} from{i+1:03}\n\n'
s+='theorem image_decodePrefix : decodePrefix cleanImage.words cleanImage.intentions := from000\n\n#print axioms image_decodePrefix\nend SClean.DecodeAssembly\n'
(p/'DecodeAssembly.lean').write_text(s)
s='import SClean.DecodeAssembly\nimport Validator.S3.Source\n\nnamespace SClean\nopen Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc\n'+header
s+='theorem clean_fast_placement : FastPlacement lexerS3 cleanImage := by\n  refine ⟨?_,?_,?_,?_,?_,?_,DecodeAssembly.image_decodePrefix,?_,?_,?_,?_,?_⟩\n  all_goals decide +kernel\n\n'
s+='theorem clean_placement : ImagePlacement lexerS3 cleanImage :=\n  Encode.placementCheck_sound lexerS3 cleanImage (fastPlacement_check lexerS3 cleanImage clean_fast_placement)\n\n'
s+='theorem clean_compatible : FragmentV1Machine.Compatible cleanImage.toArtifact lexerS3 := clean_placement.1\n\n'
s+='theorem clean_coverage : FragmentV1Machine.Coverage lexerS3 cleanImage.toArtifact :=\n  FragmentV1Machine.universal_coverage cleanImage.toArtifact clean_compatible\n\n#print axioms clean_placement\n#print axioms clean_coverage\nend SClean\n'
(p/'ImagePlacement.lean').write_text(s)
s='import SClean.Position\n\nnamespace SClean.PositionFacts\n'+header
s+='theorem root : Position.point 0 = 0 := by decide +kernel\n'
s+='theorem finish : Position.point 8985 = 6027 := by decide +kernel\n'
for i in range(141):
 s+=f'theorem block{i:03} : Position.blockCheck {i} = true := by decide +kernel\n'
s+='end SClean.PositionFacts\n'
(p/'PositionFacts.lean').write_text(s)
