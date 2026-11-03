#!/usr/bin/env python3
"""[observed] Emit proposition/instance pairs; no proof evaluation during build."""
from pathlib import Path
import re
P = Path(__file__).resolve().parent
header = '''import Layout.Dscan.Integration.Axioms
import SDscan.Split.Line.RootChecks.G06
import SDscan.Split.Line.DemandChecks.G07

-- @ref LLP 0010.002#2-choices — each definition names an independently checked computation.
namespace Diag1k.Probes
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Layout Layout.Dscan.SliceG
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
'''
rows = []
def add(n, p):
    rows.append(f'def {n} : Prop := {p}\ndef {n}_dec : Decidable {n} := by unfold {n}; infer_instance\n')
add('smoke', 'True')
add('positions_order', '(List.range 940).all (fun i => (order[i]?.bind fun p => positions[p]?) == some i) = true')
add('order_lookup', '(List.range 940).all (fun i => (order[i]?).isSome) = true')
add('positions_lookup', '(List.range 940).all (fun i => (positions[i]?).isSome) = true')
add('order_list', 'order.toList.all (fun i => i < 940) = true')
add('blocks_positive', 'blocks.all (fun b => b.words != 0) = true')
add('blocks_positive_list', 'blocks.toList.all (fun b => b.words != 0) = true')
add('new_chain', 'chain Block.newStart Block.newWords 0 map.physical 4266 = true')
add('physical_size', 'map.physical.length = 940')
source = (P.parent/'validator-layout/Layout/Dscan/SliceG/Map.lean').read_text()
bs = re.findall(r'⟨(\d+), (\d+), (\d+), \.(\w+)⟩', source.split('def order')[0])
order = list(map(int,re.findall(r'\d+',source.split('def order : Array Nat := #[')[1].split(']')[0])))
physical='['+',\n'.join('⟨'+','.join([*bs[i][:3],'.'+bs[i][3]])+'⟩' for i in order)+']'
(P/'Diag1k/Physical.lean').write_text('import Layout.Dscan.SliceG.Map\nnamespace Diag1k\nopen Layout\ndef physicalLiteral : List Block := '+physical+'\nend Diag1k\n')
header='import Diag1k.Physical\n'+header
add('physical_bridge','map.physical = Diag1k.physicalLiteral')
add('chain_literal','chain Block.newStart Block.newWords 0 Diag1k.physicalLiteral 4266 = true')
for label, b in [('b43','⟨281,74,2424,.unchanged⟩'),('b906','⟨4254,1,297,.unchanged⟩')]:
    o,n,l = (281,2424,74) if label=='b43' else (4254,297,1)
    add(label+'_full',f'searchedAccepted {b} = true')
    add(label+'_body',f'bodyVia (quickMap map blockHint) pinnedView map {b} = true')
    add(label+'_tail',f'instructionVia (quickMap map blockHint) pinnedView map {o+l-1} {n+l-1} = true')
    add(label+'_fallthrough',f'fallthroughVia (quickMap map blockHint) {o+l} {n+l} = true')
    add(label+'_reads',f'(List.range {l}).all (fun k => (pinnedRead ({o}+k)).isSome && (newRead ({n}+k)).isSome) = true')
    add(label+'_decode',f'(List.range {l}).all (fun k => ((pinnedRead ({o}+k)).bind decode).isSome && ((newRead ({n}+k)).bind decode).isSome) = true')
    add(label+'_word_equal',f'(List.range {l}).all (fun k => pinnedRead ({o}+k) == newRead ({n}+k)) = true')
    add(label+'_map_leader',f'cachedLeader map blockHint (4*{o+l}) = true')
    add(label+'_map_relocate',f'cachedRelocate map blockHint (4*{o+l}) = some (4*{n+l})')
D='SDscan.Split.Quote.Dead'
add('dead_last', f'∀ j : Fin 34, {D}.chunk (35+j.val) = true')
for label,start,count in [('dead_chunk60',3840,64),('dead_last_all',2240,2119)]:
    rg=f'(List.range {count}).all'
    add(label+'_decode',f'{rg} (fun k => decide (decode (SDscan.WordTransport.wordAt 2 ({start}+k)) = some ({D}.code ({start}+k)))) = true')
    add(label+'_uses',f'{rg} (fun k => decide (({D}.effects ({D}.code ({start}+k))).1 &&& (127-{D}.live ({start}+k)) = 0)) = true')
    add(label+'_edges',f'{rg} (fun k => ({D}.next ({start}+k)).all (fun j => decide (j < 4359 ∧ {D}.live j &&& (127-({D}.effects ({D}.code ({start}+k))).2) &&& (127-{D}.live ({start}+k)) = 0))) = true')
add('dead_chunk60',f'{D}.chunk 60 = true')
add('source7', '∀ j : Fin 8, SDscan.Split.Quote.sourceCheck (56+j.val) = true')
add('source60', 'SDscan.Split.Quote.sourceCheck 60 = true')
for label,start,count in [('source60',3840,64),('source7',3584,512)]:
    rg=f'(List.range {count}).all'
    add(label+'_decode_list',f'{rg} (fun k => decide (decode ((SDscan.before 2).words[{start}+k]!) = some ({D}.code ({start}+k)))) = true')
    add(label+'_decode_chunks',f'{rg} (fun k => decide (decode (SDscan.WordTransport.wordAt 2 ({start}+k)) = some ({D}.code ({start}+k)))) = true')
    add(label+'_reserved',f'{rg} (fun k => SDscan.Split.Quote.reservedCheck ({D}.code ({start}+k))) = true')
add('static_all','∀ stage : Fin 5, SDscan.Static stage')
add('static_4','SDscan.Static 4')
add('static_compatible','Validator.Lower.FragmentV1.Encode.CompatibleCheck lexerS3 (SDscan.imageAt 4)')
add('static_bitmap','bitmapPrefix (SDscan.codePrefix 4) 0 (SDscan.imageAt 4).codeBitmap')
add('static_length','SDscan.codePrefix 4 ≤ (SDscan.imageAt 4).words.length')
add('static_pools','∀ pool ∈ (SDscan.imageAt 4).poolOffsets, 4*SDscan.codePrefix 4 ≤ pool.offset')
add('static_laws','Validator.Lower.FragmentV1.Encode.PlacementLawsCheck (SDscan.imageAt 4)')
L='SDscan.Split.Line'
for label,chunk in [('root47',47),('demand52',52)]:
    start=64*chunk; rg='(List.range 64).all'
    if label.startswith('root'):
        add(label,f'{L}.rootChunk {chunk} = true')
        add(label+'_sizes',f'{rg} (fun k => decide (({L}.rootRow ({start}+k)).size = 33)) = true')
        add(label+'_edges',f'{rg} (fun k => match {L}.codeAt ({start}+k) with | none => true | some instruction => ({L}.successors {L}.demandData.calls ({start}+k) instruction).all (fun next => decide (next ≤ 4423) && decide (({L}.rootRow next).size = 33))) = true')
        add(label+'_slots',f'{rg} (fun k => match {L}.codeAt ({start}+k) with | none => true | some instruction => ({L}.successors {L}.demandData.calls ({start}+k) instruction).all (fun next => (List.range 33).all (fun slot => decide ({L}.rootAt ({L}.rootRow next) slot &&& {L}.rootAt ({L}.rootTransfer instruction ({L}.rootRow ({start}+k))) slot = {L}.rootAt ({L}.rootRow next) slot)))) = true')
    else:
        add(label,f'{L}.demandChunk {chunk} = true')
        add(label+'_decode',f'{rg} (fun k => decide ({L}.codeAt ({start}+k) = decode (SDscan.WordTransport.wordAt 3 ({start}+k)))) = true')
        add(label+'_uses',f'{rg} (fun k => match {L}.codeAt ({start}+k) with | none => true | some instruction => ({L}.effects instruction).1.all ({L}.live ({start}+k)).contains) = true')
        add(label+'_edges',f'{rg} (fun k => match {L}.codeAt ({start}+k) with | none => true | some instruction => ({L}.successors {L}.demandData.calls ({start}+k) instruction).all (fun next => decide (next ≤ 4423) && (({L}.live next).filter (fun key => key ∉ ({L}.effects instruction).2)).all ({L}.live ({start}+k)).contains)) = true')
        add(label+'_calls',f'{rg} (fun k => match {L}.codeAt ({start}+k) with | some (.branch true _) => {L}.demandData.calls.contains ({start}+k) | _ => true) = true')
(P/'Diag1k/Probes.lean').write_text(header+'\n'.join(rows)+'\nend Diag1k.Probes\n')
(P.parent/'raw/ck1k/probe-names.txt').write_text('\n'.join(re.findall(r'^def (\w+) : Prop', '\n'.join(rows),re.M))+'\n')
