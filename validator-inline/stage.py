#!/usr/bin/env python3
"""Instantiate V2's bounded kernel checks for the inline candidate.

@ref LLP 0002.003#34-producers — native quotations supply data; every equality is kernel checked.
Templates are existing proofs, read without mutation. Generated Lean contains
proof schemas and quotations, not expanded word or IR arrays.
"""
from pathlib import Path
import json
import math

HERE=Path(__file__).resolve().parent
ROOT=HERE.parent
OUT=HERE/'SInline/Stage'
V2=ROOT/'validator-s4v2r/S4V2R/V2/Stage'
SHAPE=ROOT/'validator-s4shape/S4Shape/V2'
COUNTS=json.loads((HERE/'raw/inline/stage-counts.json').read_text())
COMMON='''-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

'''
FN=['LaserFragment.fn_950','LaserFragment.fn_942','LaserFragment.fn_944',
    'LaserFragment.fn_939','LaserFragment.fn_940','LaserFragment.fn_948',
    'S4Shape.V2.shapeEmit','LaserFragment.fn_943','S4Shape.V2.shapeIdent','LaserFragment.fn_949',
    'LaserFragment.fn_937','LaserFragment.fn_938','LaserFragment.fn_946','LaserFragment.fn_947',
    'LaserFragment.fn_941','LaserFragment.fn_951','SInline.inlineScan','SInline.inlineRoot']
EMISSION=[FN[-1],*FN[:-1]]


def write(name,s):
 p=OUT/(name+'.lean');p.parent.mkdir(parents=True,exist_ok=True);p.write_text(s)


def port(s):
 for a,b in [('S4V2R.V2.Stage','SInline.Stage'),
             ('S4Shape.V2.compilationEmit','S4Shape.V2.shapeEmit'),
             ('S4Shape.V2.compilationIdent','S4Shape.V2.shapeIdent'),
             ('S4Shape.V2.compilationRoot','SInline.inlineRoot'),
             ('S4Shape.V2.compilationScan','SInline.inlineScan'),
             ('v2r_lowered%','inline_lowered%'),('v2r_image%','inline_image%'),
             ('8246','8967'),('8324','9045'),('32984','35868')]:s=s.replace(a,b)
 s=s.replace('staged checks on the literal V2 candidate.', 'staged checks on the literal inline candidate.')
 return s


def shape_port(s):
 s=s.replace('namespace S4Shape.V2','namespace SInline.Stage').replace('end S4Shape.V2','end SInline.Stage')
 s=s.replace('import S4Shape.V2.Frames.', 'import SInline.Stage.Frames.')
 s=s.replace('import S4Shape.V2.Validation.', 'import SInline.Stage.Validation.')
 for a,b in [('compilationProgram','program'),('compilationAllocation','plannedAllocation'),
             ('compilationEmit',FN[6]),('compilationIdent',FN[8]),
             ('compilationScan',FN[16]),('compilationRoot',FN[17])]:s=s.replace(a,b)
 return s


def chain(names):
 return ' ++ ('.join(names+['[]'])+')'*len(names)


write('ProgramData','import SInline.Program\nimport S4Homes.Compiler\n\n'+COMMON+'''
def program : Program := SInline.inlineProgram
def plannedAllocation : AllocationCandidate := plan program
end SInline.Stage
''')
for i in range(18):
 s=shape_port((SHAPE/f'Frames/F{i:02}.lean').read_text())
 if i==0:s=s.replace('import S4Shape.V2.AllocationSnapshots','import S4Shape.V2.AllocationSnapshots\nimport SInline.Stage.ProgramData')
 write(f'Frames/F{i:02}',s)
s=shape_port((SHAPE/'CheckedAllocation.lean').read_text())
a=s.index('syntax (name := compilationNatSnapshot)');b=s.index('private theorem frame00_offset')
s=s[:a]+s[b:]
s='import S4Shape.V2.CheckedAllocation\n'+s
s=s.replace('plannedAllocation,plan,program,planFrames,checkedAllocation,',
            'plannedAllocation,plan,program,SInline.inlineProgram,planFrames,checkedAllocation,')
write('CheckedAllocation',s)
s=shape_port((SHAPE/'ValidationSupport.lean').read_text())
s=s.replace('import S4Shape.V2.CompilationData','import SInline.Stage.ProgramData\nimport Validator.Lower.FragmentV1Alloc.Snapshots')
write('ValidationSupport',s)
for i in range(18):
 s=shape_port((SHAPE/f'Validation/F{i:02}.lean').read_text())
 s=s.replace('import S4Shape.V2.ValidationSupport','import SInline.Stage.ValidationSupport')
 write(f'Validation/F{i:02}',s)
s=shape_port((SHAPE/'Validation.lean').read_text())
write('Validation',s)
write('Program','import SInline.Stage.CheckedAllocation\nimport SInline.Stage.Validation\n\n'+COMMON+'''
def allocation : AllocationCandidate := checkedAllocation

theorem validated : program.validate = .ok () := compilation_validated

theorem allocation_checked : check program allocation = .ok () := by
  change check program checkedAllocation = .ok ()
  rw [← compilation_allocation_plan]
  exact compilation_check

theorem entry_shape : EntryShape program := by decide +kernel

theorem no_lanes : program.functions.any (fun fn => fn.locals.any (fun d => d.ty == .lane128)) = false := by decide +kernel

theorem preparations : program.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) = true := by decide +kernel
end SInline.Stage
''')
for name in ['Snapshots','Lowered','ResolutionSnapshot','ResolvedSupport','Resolution','ImageSnapshot',
             'LexerData','EncodingProof','LayoutProof','FastPlacement','Compilation']:
 s=port((V2/(name+'.lean')).read_text())
 write(name,s)
for category in ['Lowered','Labelled']:
 for i in range(18):write(f'{category}/F{i:02}',port((V2/f'{category}/F{i:02}.lean').read_text()))
# The expanded scanner's label pass exceeds a monolithic 30 GB check.
label_chunks=math.ceil(COUNTS[17]['items']/1024)
for j in range(label_chunks):
 previous='lexerLabels16' if j==0 else f'lexerLabelPart17{j-1:02}'
 imports='import SInline.Stage.Labelled.F16\nimport S4Homes.R1.ResolvedSupport\n' if j==0 else f'import SInline.Stage.Labelled.Blocks.F17C{j-1:02}\n'
 write(f'Labelled/Blocks/F17C{j:02}',imports+'\n'+COMMON+f"""
def lexerLabelItems17{j:02} : List Encode.Item := lexerLowered17.items.reverse.drop {j*1024} |>.take 1024
def lexerLabelPart17{j:02} : Labels × Nat := labels% (gatherLabels lexerLabelItems17{j:02} {previous}.2 {previous}.1)
theorem lexerLabelPart17{j:02}_eq : gatherLabels lexerLabelItems17{j:02} {previous}.2 {previous}.1 = .ok lexerLabelPart17{j:02} := by snapshot_rfl
end SInline.Stage
""")
write('Labelled/F17',f'import SInline.Stage.Labelled.Blocks.F17C{label_chunks-1:02}\n\n'+COMMON+f"""
def lexerLabels17 : Labels × Nat := lexerLabelPart17{label_chunks-1:02}
theorem lexerLabelItems17_chunks : lexerLowered17.items.reverse = {chain([f'lexerLabelItems17{j:02}' for j in range(label_chunks)])} := by snapshot_rfl
theorem lexerLabels17_eq : gatherLabels lexerLowered17.items.reverse lexerLabels16.2 lexerLabels16.1 = .ok lexerLabels17 := by
  rw [lexerLabelItems17_chunks]
  rw [{', '.join(f'Validator.Lower.FragmentV1.S4Homes.R1.gatherLabels_append_ok lexerLabelPart17{j:02}_eq' for j in range(label_chunks))}]
  rfl
#print axioms lexerLabels17_eq
end SInline.Stage
""")

for i,count in enumerate(COUNTS):
 f=f'{i:02}';chunks=max(1,math.ceil(count['items']/1024),math.ceil(count['nodes']/256))
 base='0' if i==0 else f'lexerLabels{i-1:02}.2'
 for j in range(chunks):
  q=f'{j:02}';tag=f+q
  imports='import SInline.Stage.ResolvedSupport\n' if j==0 else f'import SInline.Stage.Resolved.Blocks.F{f}C{j-1:02}\n'
  step='' if j==0 else f'''theorem lexerPCStep{f}{j-1:02} : lexerPC{f}{j-1:02} + itemBytes lexerItemChunk{f}{j-1:02} = lexerPC{tag} := by snapshot_rfl
'''
  write(f'Resolved/Blocks/F{f}C{q}',imports+'\n'+COMMON+f'''
def lexerItemChunk{tag} : List Encode.Item := lexerLowered{f}.items.reverse.drop {j*1024} |>.take 1024
def lexerNodeChunk{tag} : List SymbolicNode := lexerLowered{f}.nodes.reverse.drop {j*256} |>.take 256
def lexerPC{tag} : Nat := {base} + itemBytes (lexerLowered{f}.items.reverse.take {j*1024})
def lexerResolvedChunk{tag} : List Arm64.Instr := resolved_instructions%
  (resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk{tag} lexerPC{tag})
def lexerResolvedNodeChunk{tag} : List NodeBoundary := resolved_nodes%
  (lexerNodeChunk{tag}.mapM (resolveNode lexerLabels17.1)) from {EMISSION[i]}

theorem lexerResolvedChunk{tag}_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerItemChunk{tag} lexerPC{tag} = .ok lexerResolvedChunk{tag} := by snapshot_rfl
theorem lexerResolvedNodeChunk{tag}_eq : lexerNodeChunk{tag}.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodeChunk{tag} := by snapshot_rfl
{step}
#print axioms lexerResolvedChunk{tag}_eq
end SInline.Stage
''')
  # Keep all resolution modules on a single dependency chain.
 imports=f'import SInline.Stage.Resolved.Blocks.F{f}C{chunks-1:02}\n'
 if i:imports+=f'import SInline.Stage.Resolved.F{i-1:02}\n'
 instructions=chain([f'lexerResolvedChunk{f}{j:02}' for j in range(chunks)])
 nodes=chain([f'lexerResolvedNodeChunk{f}{j:02}' for j in range(chunks)])
 items=chain([f'lexerItemChunk{f}{j:02}' for j in range(chunks)])
 nodeinputs=chain([f'lexerNodeChunk{f}{j:02}' for j in range(chunks)])
 instruction_steps=[]
 for j in range(chunks):
  instruction_steps.append(f'resolveItems_append_ok lexerResolvedChunk{f}{j:02}_eq')
  if j<chunks-1:instruction_steps.append(f'lexerPCStep{f}{j:02}')
 node_steps=', '.join(f'mapM_append_ok lexerResolvedNodeChunk{f}{j:02}_eq' for j in range(chunks))
 write(f'Resolved/F{f}',imports+'\n'+COMMON+f'''
def lexerResolvedInstructions{f} : List Arm64.Instr := {instructions}
def lexerResolvedNodes{f} : List NodeBoundary := {nodes}
def lexerResolvedCalls{f} : List CallBoundary := resolved_calls%
  (lexerLowered{f}.calls.reverse.mapM (resolveCall lexerLabels17.1)) from {EMISSION[i]}

theorem lexerItemChunks{f} : lexerLowered{f}.items.reverse = {items} := by snapshot_rfl
theorem lexerNodeChunks{f} : lexerLowered{f}.nodes.reverse = {nodeinputs} := by snapshot_rfl

theorem lexerResolvedInstructions{f}_eq : resolveItems lexerLabels17.1 lexerAllLabels.1 lexerLowered{f}.items.reverse {base} = .ok lexerResolvedInstructions{f} := by
  rewrite [lexerItemChunks{f}]
  change resolveItems lexerLabels17.1 lexerAllLabels.1 _ lexerPC{f}00 = _
  rewrite [{', '.join(instruction_steps)}]
  rfl

theorem lexerResolvedNodes{f}_eq : lexerLowered{f}.nodes.reverse.mapM (resolveNode lexerLabels17.1) = .ok lexerResolvedNodes{f} := by
  rewrite [lexerNodeChunks{f}]
  rewrite [{node_steps}]
  rfl

theorem lexerResolvedCalls{f}_eq : lexerLowered{f}.calls.reverse.mapM (resolveCall lexerLabels17.1) = .ok lexerResolvedCalls{f} := by snapshot_rfl
theorem lexerByteStep{f} : {base} + itemBytes lexerLowered{f}.items.reverse = lexerLabels{f}.2 := by snapshot_rfl
end SInline.Stage
''')
enc_chunks=math.ceil(8967/512)
for i in range(enc_chunks):
 s=port((V2/'Encoded/F00.lean').read_text()).replace('Chunk00',f'Chunk{i:02}').replace('Encoded00',f'Encoded{i:02}')
 s=s.replace('.drop 0',f'.drop {i*512}')
 if i == enc_chunks-1:s=s.replace('lexerImage.words.drop','(lexerImage.words.take 8967).drop')
 write(f'Encoded/F{i:02}',s)
imports=''.join(f'import SInline.Stage.Encoded.F{i:02}\n' for i in range(enc_chunks))
write('Encoded',imports+'\n'+COMMON+f'''
def lexerCodeWords : List (BitVec 32) := lexerImage.words.take 8967

theorem lexerInstruction_chunks : lexerImage.intentions = {chain([f'lexerInstructionChunk{i:02}' for i in range(enc_chunks)])} := by snapshot_rfl
theorem lexerWord_chunks : lexerCodeWords = {chain([f'lexerWordChunk{i:02}' for i in range(enc_chunks)])} := by snapshot_rfl

theorem lexer_encoded : encodeInstructions lexerImage.intentions = .ok lexerCodeWords := by
  rw [lexerInstruction_chunks]
  rw [{', '.join(f'encodeInstructions_append_ok lexerEncoded{i:02}' for i in range(enc_chunks))}, encodeInstructions]
  rw [lexerWord_chunks]
  rfl
#print axioms lexer_encoded
end SInline.Stage
''')
(HERE/'SInline/Compilation.lean').write_text('import SInline.Stage.Compilation\nimport SInline.Image\n\n'+COMMON.replace('namespace SInline.Stage','namespace SInline')+'''
theorem recipe_compiles : (S4Homes.compiler atomicWide).compile_with inlineProgram inlineAllocation = .ok inlineRecipeImage := by
  change (S4Homes.compiler atomicWide).compile_with inlineProgram inlineAllocation = .ok Stage.lexerImage
  rw [show inlineAllocation = Stage.allocation from Stage.compilation_allocation_plan]
  exact Stage.candidate_compiles
#print axioms recipe_compiles
end SInline
''')
print('generated',len(list(OUT.rglob('*.lean'))),'staged proof modules')
