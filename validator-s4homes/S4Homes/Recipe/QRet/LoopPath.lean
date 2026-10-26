import S4Homes.Recipe.QRet.LoopResolution

/-!
[observed] S3 structured-join paths execute only PC-changing instructions.
S4 control transport retains all relation fields, including suspended spills.
-- @ref LLP 0002.003#118-s4-the-route — execute configured joins after loop completion.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc RowSyntax
open Encode (Item Label)
open Simulation.Statements (relative_target)
set_option backward.isDefEq.respectTransparency false

def Marked (items : List Item) (label : Label) : Prop :=
  ∃ before after, items = before ++ .label label :: after

inductive Flow (items : List Item) : Label → Label → Prop where
  | refl (label) : Flow items label label
  | adjacent (before after) (first second)
      (shape : items = before ++ .label first :: .label second :: after) : Flow items first second
  | jump (before after) (first second)
      (shape : items = before ++ .label first :: .branch false second :: after)
      (target : Marked items second) : Flow items first second
  | trans {first middle last} : Flow items first middle → Flow items middle last → Flow items first last

theorem Marked.embed {items : List Item} {label : Label} (h : Marked items label)
    (before after : List Item) : Marked (before++items++after) label := by
  obtain ⟨left, right, shape⟩ := h
  exact ⟨before++left, right++after, by simp [shape, List.append_assoc]⟩

theorem Flow.embed {items : List Item} {first last : Label} (h : Flow items first last)
    (before after : List Item) : Flow (before++items++after) first last := by
  induction h with
  | refl label => exact .refl _
  | adjacent left right a b shape =>
    exact .adjacent (before++left) (right++after) a b (by simp [shape, List.append_assoc])
  | jump left right a b shape target =>
    exact .jump (before++left) (right++after) a b (by simp [shape, List.append_assoc]) (target.embed before after)
  | trans _ _ ihFirst ihLast => exact .trans ihFirst ihLast

theorem marked_lookup {image : Image} (stream : Stream image) {label : Label}
    (h : Marked stream.symbolic.items label) : ∃ byte, stream.labels.get? label = some byte := by
  obtain ⟨before, after, shape⟩ := h
  have gathered := stream.gathered
  rw [shape] at gathered
  refine ⟨itemBytes before, ?_⟩
  simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using
    gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered

def AtLabel {image : Image} (stream : Stream image) (a : EntryInput)
    (s : FragmentV1Machine.State) (label : Label) : Prop :=
  ∃ byte, stream.labels.get? label = some byte ∧ s.machine.pc = a.imageBase + BitVec.ofNat 64 byte

theorem Flow.execute {p : Program} {image : Image} (stream : Stream image)
    {first last : Label} (flow : Flow stream.symbolic.items first last)
    {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (data : QRet.DataRel p image a ir s) (pc : AtLabel stream a s first) :
    ∃ t, Word.Segment image s t ∧ QRet.DataRel p image a ir t ∧ AtLabel stream a t last := by
  induction flow generalizing s with
  | refl label => exact ⟨s, .refl _ _, data, pc⟩
  | adjacent before after first second shape =>
    have gathered := stream.gathered
    rw [shape] at gathered
    obtain ⟨labels, byte, prior, rest⟩ := gatherLabels_split gathered
    have wf := (gatherLabels_properties _ _ _ _ _ Std.TreeMap.Raw.WF.empty prior).1
    have same := gatherLabels_consecutive wf rest
    obtain ⟨start, lookup, pc⟩ := pc
    exact ⟨s, .refl _ _, data, start, by simpa only [Std.TreeMap.Raw.get?_eq_getElem?] using same.symm.trans lookup, pc⟩
  | jump before after first second shape target =>
    obtain ⟨destination, lookup⟩ := marked_lookup stream target
    have gathered := stream.gathered
    rw [shape] at gathered
    have firstLookup : stream.labels.get? first = some (itemBytes before) := by
      simpa only [Std.TreeMap.Raw.get?_eq_getElem?, Nat.zero_add] using
        gatherLabels_locates Std.TreeMap.Raw.WF.empty gathered
    obtain ⟨start, startLookup, pc⟩ := pc
    have startEq : start = itemBytes before := Option.some.inj (startLookup.symm.trans firstLookup)
    rw [startEq] at pc
    obtain ⟨index, bytes, instruction⟩ := branch_at stream (before++[.label first]) after second destination
      (by simpa only [List.append_assoc, List.cons_append, List.nil_append] using shape) lookup
    have beforeBytes : itemBytes (before++[.label first]) = itemBytes before := by simp [itemBytes_append, itemBytes]
    rw [beforeBytes] at bytes instruction
    obtain ⟨segment, data'⟩ := QRet.control_instruction data (.branch _) index instruction (by simpa only [← bytes] using pc)
    refine ⟨_, segment, data', destination, lookup, ?_⟩
    change s.machine.pc + BitVec.ofInt 64 ((destination : Int) - itemBytes before) = _
    rw [pc]
    exact relative_target _ _ _
  | trans left right ihLeft ihRight =>
    obtain ⟨u, firstSegment, firstData, firstPC⟩ := ihLeft data pc
    obtain ⟨t, lastSegment, lastData, lastPC⟩ := ihRight firstData firstPC
    exact ⟨t, firstSegment.trans lastSegment, lastData, lastPC⟩


#print axioms Flow.execute
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
