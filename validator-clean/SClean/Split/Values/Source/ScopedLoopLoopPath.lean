/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedLoopLoopPath.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedControl
import S4Homes.Recipe.QRet.LoopPath

/-!
[inferred] Strengthen the existing loop-exit proof with public scope, using
scoped expressions and PC-only corridors with unchanged syntax evidence.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through false tests and loop completion.
-/
namespace SClean.Split.Values.Source.ScopedLoop
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.Recipe S4Homes.Recipe.QRet S4Homes.Recipe.QRet.LoopProof
open FragmentV1Alloc S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.Encode (Item Label)
open Simulation.Statements (point_eq_head function_lookup loop_test_parent function_at_node source_subtree evalBool_eval relative_target loop_break_source loop_test_source)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem flow_execute (scopeFrame codeBase : Addr) {p : Program} {image : Image} (stream : Stream image)
    {first last : Label} (flow : S4Homes.Recipe.QRet.LoopProof.Flow stream.symbolic.items first last)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : S4Homes.Recipe.QRet.DataRel p image a ir s) (pc : S4Homes.Recipe.QRet.LoopProof.AtLabel stream a s first) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ S4Homes.Recipe.QRet.DataRel p image a ir t ∧ S4Homes.Recipe.QRet.LoopProof.AtLabel stream a t last := by
  induction flow generalizing s with
  | refl label => exact ⟨s, PublicSegments.refl image scopeFrame codeBase s, data, pc⟩
  | adjacent before after first second shape =>
    have gathered := stream.gathered
    rw [shape] at gathered
    obtain ⟨labels, byte, prior, rest⟩ := gatherLabels_split gathered
    have wf := (gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty prior).1
    have same := gatherLabels_consecutive wf rest
    obtain ⟨start, lookup, pc⟩ := pc
    exact ⟨s, PublicSegments.refl image scopeFrame codeBase s, data, start, by simpa only [Std.TreeMap.Raw.get?_eq_getElem?] using same.symm.trans lookup, pc⟩
  | jump before after first second shape target =>
    obtain ⟨destination, lookup⟩ := S4Homes.Recipe.QRet.LoopProof.marked_lookup stream target
    have gathered := stream.gathered
    rw [shape] at gathered
    have firstLookup : stream.labels.get? first = some (itemBytes before) := by
      simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using
        gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
    obtain ⟨start, startLookup, pc⟩ := pc
    have startEq : start = itemBytes before := Option.some.inj (startLookup.symm.trans firstLookup)
    rw [startEq] at pc
    obtain ⟨index, bytes, instruction⟩ := S4Homes.Recipe.QRet.RowSyntax.branch_at stream (before++[.label first]) after second destination
      (by simpa only [List.append_assoc, List.cons_append, List.nil_append] using shape) lookup
    have beforeBytes : itemBytes (before++[.label first]) = itemBytes before := by simp [S4Homes.Recipe.QRet.RowSyntax.itemBytes_append, itemBytes]
    rw [beforeBytes] at bytes instruction
    obtain ⟨segment, data'⟩ := ScopedControl.instruction data (.branch _) index instruction (by simpa only [← bytes] using pc) scopeFrame codeBase
    refine ⟨_, segment, data', destination, lookup, ?_⟩
    change s.machine.pc + BitVec.ofInt 64 ((destination : Int) - itemBytes before) = _
    rw [pc]
    exact relative_target _ _ _
  | trans left right ihLeft ihRight =>
    obtain ⟨u, firstSegment, firstData, firstPC⟩ := ihLeft data pc
    obtain ⟨t, lastSegment, lastData, lastPC⟩ := ihRight firstData firstPC
    exact ⟨t, PublicSegments.trans firstSegment lastSegment, lastData, lastPC⟩


end SClean.Split.Values.Source.ScopedLoop
