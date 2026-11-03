import Diag1k.Physical
import Layout.Dscan.Integration.Axioms
import SDscan.Split.Line.RootChecks.G06
import SDscan.Split.Line.DemandChecks.G07

-- @ref LLP 0010.002#2-choices — each definition names an independently checked computation.
namespace Diag1k.Probes
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Layout Layout.Dscan.SliceG
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
def smoke : Prop := True
def smoke_dec : Decidable smoke := by unfold smoke; infer_instance

def positions_order : Prop := (List.range 940).all (fun i => (order[i]?.bind fun p => positions[p]?) == some i) = true
def positions_order_dec : Decidable positions_order := by unfold positions_order; infer_instance

def order_lookup : Prop := (List.range 940).all (fun i => (order[i]?).isSome) = true
def order_lookup_dec : Decidable order_lookup := by unfold order_lookup; infer_instance

def positions_lookup : Prop := (List.range 940).all (fun i => (positions[i]?).isSome) = true
def positions_lookup_dec : Decidable positions_lookup := by unfold positions_lookup; infer_instance

def order_list : Prop := order.toList.all (fun i => i < 940) = true
def order_list_dec : Decidable order_list := by unfold order_list; infer_instance

def blocks_positive : Prop := blocks.all (fun b => b.words != 0) = true
def blocks_positive_dec : Decidable blocks_positive := by unfold blocks_positive; infer_instance

def blocks_positive_list : Prop := blocks.toList.all (fun b => b.words != 0) = true
def blocks_positive_list_dec : Decidable blocks_positive_list := by unfold blocks_positive_list; infer_instance

def new_chain : Prop := chain Block.newStart Block.newWords 0 map.physical 4266 = true
def new_chain_dec : Decidable new_chain := by unfold new_chain; infer_instance

def physical_size : Prop := map.physical.length = 940
def physical_size_dec : Decidable physical_size := by unfold physical_size; infer_instance

def physical_bridge : Prop := map.physical = Diag1k.physicalLiteral
def physical_bridge_dec : Decidable physical_bridge := by unfold physical_bridge; infer_instance

def chain_literal : Prop := chain Block.newStart Block.newWords 0 Diag1k.physicalLiteral 4266 = true
def chain_literal_dec : Decidable chain_literal := by unfold chain_literal; infer_instance

def b43_full : Prop := searchedAccepted ⟨281,74,2424,.unchanged⟩ = true
def b43_full_dec : Decidable b43_full := by unfold b43_full; infer_instance

def b43_body : Prop := bodyVia (quickMap map blockHint) pinnedView map ⟨281,74,2424,.unchanged⟩ = true
def b43_body_dec : Decidable b43_body := by unfold b43_body; infer_instance

def b43_tail : Prop := instructionVia (quickMap map blockHint) pinnedView map 354 2497 = true
def b43_tail_dec : Decidable b43_tail := by unfold b43_tail; infer_instance

def b43_fallthrough : Prop := fallthroughVia (quickMap map blockHint) 355 2498 = true
def b43_fallthrough_dec : Decidable b43_fallthrough := by unfold b43_fallthrough; infer_instance

def b43_reads : Prop := (List.range 74).all (fun k => (pinnedRead (281+k)).isSome && (newRead (2424+k)).isSome) = true
def b43_reads_dec : Decidable b43_reads := by unfold b43_reads; infer_instance

def b43_decode : Prop := (List.range 74).all (fun k => ((pinnedRead (281+k)).bind decode).isSome && ((newRead (2424+k)).bind decode).isSome) = true
def b43_decode_dec : Decidable b43_decode := by unfold b43_decode; infer_instance

def b43_word_equal : Prop := (List.range 74).all (fun k => pinnedRead (281+k) == newRead (2424+k)) = true
def b43_word_equal_dec : Decidable b43_word_equal := by unfold b43_word_equal; infer_instance

def b43_map_leader : Prop := cachedLeader map blockHint (4*355) = true
def b43_map_leader_dec : Decidable b43_map_leader := by unfold b43_map_leader; infer_instance

def b43_map_relocate : Prop := cachedRelocate map blockHint (4*355) = some (4*2498)
def b43_map_relocate_dec : Decidable b43_map_relocate := by unfold b43_map_relocate; infer_instance

def b906_full : Prop := searchedAccepted ⟨4254,1,297,.unchanged⟩ = true
def b906_full_dec : Decidable b906_full := by unfold b906_full; infer_instance

def b906_body : Prop := bodyVia (quickMap map blockHint) pinnedView map ⟨4254,1,297,.unchanged⟩ = true
def b906_body_dec : Decidable b906_body := by unfold b906_body; infer_instance

def b906_tail : Prop := instructionVia (quickMap map blockHint) pinnedView map 4254 297 = true
def b906_tail_dec : Decidable b906_tail := by unfold b906_tail; infer_instance

def b906_fallthrough : Prop := fallthroughVia (quickMap map blockHint) 4255 298 = true
def b906_fallthrough_dec : Decidable b906_fallthrough := by unfold b906_fallthrough; infer_instance

def b906_reads : Prop := (List.range 1).all (fun k => (pinnedRead (4254+k)).isSome && (newRead (297+k)).isSome) = true
def b906_reads_dec : Decidable b906_reads := by unfold b906_reads; infer_instance

def b906_decode : Prop := (List.range 1).all (fun k => ((pinnedRead (4254+k)).bind decode).isSome && ((newRead (297+k)).bind decode).isSome) = true
def b906_decode_dec : Decidable b906_decode := by unfold b906_decode; infer_instance

def b906_word_equal : Prop := (List.range 1).all (fun k => pinnedRead (4254+k) == newRead (297+k)) = true
def b906_word_equal_dec : Decidable b906_word_equal := by unfold b906_word_equal; infer_instance

def b906_map_leader : Prop := cachedLeader map blockHint (4*4255) = true
def b906_map_leader_dec : Decidable b906_map_leader := by unfold b906_map_leader; infer_instance

def b906_map_relocate : Prop := cachedRelocate map blockHint (4*4255) = some (4*298)
def b906_map_relocate_dec : Decidable b906_map_relocate := by unfold b906_map_relocate; infer_instance

def dead_last : Prop := ∀ j : Fin 34, SDscan.Split.Quote.Dead.chunk (35+j.val) = true
def dead_last_dec : Decidable dead_last := by unfold dead_last; infer_instance

def dead_chunk60_decode : Prop := (List.range 64).all (fun k => decide (decode (SDscan.WordTransport.wordAt 2 (3840+k)) = some (SDscan.Split.Quote.Dead.code (3840+k)))) = true
def dead_chunk60_decode_dec : Decidable dead_chunk60_decode := by unfold dead_chunk60_decode; infer_instance

def dead_chunk60_uses : Prop := (List.range 64).all (fun k => decide ((SDscan.Split.Quote.Dead.effects (SDscan.Split.Quote.Dead.code (3840+k))).1 &&& (127-SDscan.Split.Quote.Dead.live (3840+k)) = 0)) = true
def dead_chunk60_uses_dec : Decidable dead_chunk60_uses := by unfold dead_chunk60_uses; infer_instance

def dead_chunk60_edges : Prop := (List.range 64).all (fun k => (SDscan.Split.Quote.Dead.next (3840+k)).all (fun j => decide (j < 4359 ∧ SDscan.Split.Quote.Dead.live j &&& (127-(SDscan.Split.Quote.Dead.effects (SDscan.Split.Quote.Dead.code (3840+k))).2) &&& (127-SDscan.Split.Quote.Dead.live (3840+k)) = 0))) = true
def dead_chunk60_edges_dec : Decidable dead_chunk60_edges := by unfold dead_chunk60_edges; infer_instance

def dead_last_all_decode : Prop := (List.range 2119).all (fun k => decide (decode (SDscan.WordTransport.wordAt 2 (2240+k)) = some (SDscan.Split.Quote.Dead.code (2240+k)))) = true
def dead_last_all_decode_dec : Decidable dead_last_all_decode := by unfold dead_last_all_decode; infer_instance

def dead_last_all_uses : Prop := (List.range 2119).all (fun k => decide ((SDscan.Split.Quote.Dead.effects (SDscan.Split.Quote.Dead.code (2240+k))).1 &&& (127-SDscan.Split.Quote.Dead.live (2240+k)) = 0)) = true
def dead_last_all_uses_dec : Decidable dead_last_all_uses := by unfold dead_last_all_uses; infer_instance

def dead_last_all_edges : Prop := (List.range 2119).all (fun k => (SDscan.Split.Quote.Dead.next (2240+k)).all (fun j => decide (j < 4359 ∧ SDscan.Split.Quote.Dead.live j &&& (127-(SDscan.Split.Quote.Dead.effects (SDscan.Split.Quote.Dead.code (2240+k))).2) &&& (127-SDscan.Split.Quote.Dead.live (2240+k)) = 0))) = true
def dead_last_all_edges_dec : Decidable dead_last_all_edges := by unfold dead_last_all_edges; infer_instance

def dead_chunk60 : Prop := SDscan.Split.Quote.Dead.chunk 60 = true
def dead_chunk60_dec : Decidable dead_chunk60 := by unfold dead_chunk60; infer_instance

def source7 : Prop := ∀ j : Fin 8, SDscan.Split.Quote.sourceCheck (56+j.val) = true
def source7_dec : Decidable source7 := by unfold source7; infer_instance

def source60 : Prop := SDscan.Split.Quote.sourceCheck 60 = true
def source60_dec : Decidable source60 := by unfold source60; infer_instance

def source60_decode_list : Prop := (List.range 64).all (fun k => decide (decode ((SDscan.before 2).words[3840+k]!) = some (SDscan.Split.Quote.Dead.code (3840+k)))) = true
def source60_decode_list_dec : Decidable source60_decode_list := by unfold source60_decode_list; infer_instance

def source60_decode_chunks : Prop := (List.range 64).all (fun k => decide (decode (SDscan.WordTransport.wordAt 2 (3840+k)) = some (SDscan.Split.Quote.Dead.code (3840+k)))) = true
def source60_decode_chunks_dec : Decidable source60_decode_chunks := by unfold source60_decode_chunks; infer_instance

def source60_reserved : Prop := (List.range 64).all (fun k => SDscan.Split.Quote.reservedCheck (SDscan.Split.Quote.Dead.code (3840+k))) = true
def source60_reserved_dec : Decidable source60_reserved := by unfold source60_reserved; infer_instance

def source7_decode_list : Prop := (List.range 512).all (fun k => decide (decode ((SDscan.before 2).words[3584+k]!) = some (SDscan.Split.Quote.Dead.code (3584+k)))) = true
def source7_decode_list_dec : Decidable source7_decode_list := by unfold source7_decode_list; infer_instance

def source7_decode_chunks : Prop := (List.range 512).all (fun k => decide (decode (SDscan.WordTransport.wordAt 2 (3584+k)) = some (SDscan.Split.Quote.Dead.code (3584+k)))) = true
def source7_decode_chunks_dec : Decidable source7_decode_chunks := by unfold source7_decode_chunks; infer_instance

def source7_reserved : Prop := (List.range 512).all (fun k => SDscan.Split.Quote.reservedCheck (SDscan.Split.Quote.Dead.code (3584+k))) = true
def source7_reserved_dec : Decidable source7_reserved := by unfold source7_reserved; infer_instance

def static_all : Prop := ∀ stage : Fin 5, SDscan.Static stage
def static_all_dec : Decidable static_all := by unfold static_all; infer_instance

def static_4 : Prop := SDscan.Static 4
def static_4_dec : Decidable static_4 := by unfold static_4; infer_instance

def static_compatible : Prop := Validator.Lower.FragmentV1.Encode.CompatibleCheck lexerS3 (SDscan.imageAt 4)
def static_compatible_dec : Decidable static_compatible := by unfold static_compatible; infer_instance

def static_bitmap : Prop := bitmapPrefix (SDscan.codePrefix 4) 0 (SDscan.imageAt 4).codeBitmap
def static_bitmap_dec : Decidable static_bitmap := by unfold static_bitmap; infer_instance

def static_length : Prop := SDscan.codePrefix 4 ≤ (SDscan.imageAt 4).words.length
def static_length_dec : Decidable static_length := by unfold static_length; infer_instance

def static_pools : Prop := ∀ pool ∈ (SDscan.imageAt 4).poolOffsets, 4*SDscan.codePrefix 4 ≤ pool.offset
def static_pools_dec : Decidable static_pools := by unfold static_pools; infer_instance

def static_laws : Prop := Validator.Lower.FragmentV1.Encode.PlacementLawsCheck (SDscan.imageAt 4)
def static_laws_dec : Decidable static_laws := by unfold static_laws; infer_instance

def root47 : Prop := SDscan.Split.Line.rootChunk 47 = true
def root47_dec : Decidable root47 := by unfold root47; infer_instance

def root47_sizes : Prop := (List.range 64).all (fun k => decide ((SDscan.Split.Line.rootRow (3008+k)).size = 33)) = true
def root47_sizes_dec : Decidable root47_sizes := by unfold root47_sizes; infer_instance

def root47_edges : Prop := (List.range 64).all (fun k => match SDscan.Split.Line.codeAt (3008+k) with | none => true | some instruction => (SDscan.Split.Line.successors SDscan.Split.Line.demandData.calls (3008+k) instruction).all (fun next => decide (next ≤ 4423) && decide ((SDscan.Split.Line.rootRow next).size = 33))) = true
def root47_edges_dec : Decidable root47_edges := by unfold root47_edges; infer_instance

def root47_slots : Prop := (List.range 64).all (fun k => match SDscan.Split.Line.codeAt (3008+k) with | none => true | some instruction => (SDscan.Split.Line.successors SDscan.Split.Line.demandData.calls (3008+k) instruction).all (fun next => (List.range 33).all (fun slot => decide (SDscan.Split.Line.rootAt (SDscan.Split.Line.rootRow next) slot &&& SDscan.Split.Line.rootAt (SDscan.Split.Line.rootTransfer instruction (SDscan.Split.Line.rootRow (3008+k))) slot = SDscan.Split.Line.rootAt (SDscan.Split.Line.rootRow next) slot)))) = true
def root47_slots_dec : Decidable root47_slots := by unfold root47_slots; infer_instance

def demand52 : Prop := SDscan.Split.Line.demandChunk 52 = true
def demand52_dec : Decidable demand52 := by unfold demand52; infer_instance

def demand52_decode : Prop := (List.range 64).all (fun k => decide (SDscan.Split.Line.codeAt (3328+k) = decode (SDscan.WordTransport.wordAt 3 (3328+k)))) = true
def demand52_decode_dec : Decidable demand52_decode := by unfold demand52_decode; infer_instance

def demand52_uses : Prop := (List.range 64).all (fun k => match SDscan.Split.Line.codeAt (3328+k) with | none => true | some instruction => (SDscan.Split.Line.effects instruction).1.all (SDscan.Split.Line.live (3328+k)).contains) = true
def demand52_uses_dec : Decidable demand52_uses := by unfold demand52_uses; infer_instance

def demand52_edges : Prop := (List.range 64).all (fun k => match SDscan.Split.Line.codeAt (3328+k) with | none => true | some instruction => (SDscan.Split.Line.successors SDscan.Split.Line.demandData.calls (3328+k) instruction).all (fun next => decide (next ≤ 4423) && ((SDscan.Split.Line.live next).filter (fun key => key ∉ (SDscan.Split.Line.effects instruction).2)).all (SDscan.Split.Line.live (3328+k)).contains)) = true
def demand52_edges_dec : Decidable demand52_edges := by unfold demand52_edges; infer_instance

def demand52_calls : Prop := (List.range 64).all (fun k => match SDscan.Split.Line.codeAt (3328+k) with | some (.branch true _) => SDscan.Split.Line.demandData.calls.contains (3328+k) | _ => true) = true
def demand52_calls_dec : Decidable demand52_calls := by unfold demand52_calls; infer_instance

end Diag1k.Probes
