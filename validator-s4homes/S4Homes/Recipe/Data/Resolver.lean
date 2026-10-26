import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Syntax

/-!
[observed] Syntax port of `S4Homes/R3/Data/Resolver.lean` to the atomic recipe builder.

[observed] Transport S3's generic resolver leaves through R3's item map.
-- @ref LLP 0002.003#34-producers — retain actual resolved data slices.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc

theorem resolveItems_length (items : List Encode.Item) (pc : Nat) (code all : Labels)
    (instructions : List Arm64.Instr) (h : resolveItems code all items pc = .ok instructions) :
    itemBytes items = 4 * instructions.length := by
  simpa only [itemBytes_transport] using Simulation.Statements.resolveItems_length
    (items.map toS3Item) pc code all instructions (by simpa only [resolveItems_transport] using h)

theorem resolveItems_split {head tail : List Encode.Item} {pc : Nat} {code all : Labels}
    {instructions : List Arm64.Instr}
    (h : resolveItems code all (head++tail) pc = .ok instructions) :
    ∃ first last, resolveItems code all head pc = .ok first ∧
      resolveItems code all tail (pc+itemBytes head) = .ok last ∧ instructions = first++last := by
  obtain ⟨first, last, hf, hl, hi⟩ := Simulation.Statements.resolveItems_split
    (head := head.map toS3Item) (tail := tail.map toS3Item)
    (by simpa only [← resolveItems_transport, List.map_append] using h)
  exact ⟨first, last, by simpa only [resolveItems_transport] using hf,
    by simpa only [resolveItems_transport, itemBytes_transport] using hl, hi⟩

theorem resolve_instructions (code all : Labels) (instructions : List Arm64.Instr) (pc : Nat) :
    resolveItems code all (instructions.map Encode.Item.instruction) pc = .ok instructions := by
  induction instructions generalizing pc with
  | nil => rfl
  | cons i instructions ih => simp only [List.map_cons, resolveItems, resolveItem, bind, Except.bind, ih]; rfl

theorem gatherLabels_properties (items : List Encode.Item) (pc : Nat) (labels out : Labels)
    (finish : Nat) (hw : labels.WF) (h : gatherLabels items pc labels = .ok (out, finish)) :
    out.WF ∧ finish = pc + itemBytes items ∧ Simulation.Statements.LabelsExtend labels out := by
  simpa only [itemBytes_transport] using Simulation.Statements.gatherLabels_properties
    (items.map toS3Item) pc labels out finish hw (by simpa only [gatherLabels_transport] using h)

theorem withPools_properties (pools : List FragmentV1Machine.PoolOffset) (labels all : Labels)
    (hw : labels.WF) (h : withPools labels pools = .ok all) :
    all.WF ∧ Simulation.Statements.LabelsExtend labels all ∧
      ∀ pool ∈ pools, all[pool.name]? = some pool.offset :=
  Simulation.Statements.withPools_properties pools labels all hw h

theorem markedLabel_some {items : List Encode.Item} {pc finish : Nat} {initial labels : Labels}
    (hw : initial.WF) (hg : gatherLabels items pc initial = .ok (labels, finish))
    {target : Encode.Label} (hm : .label target ∈ items) : ∃ offset, labels[target]? = some offset := by
  apply Simulation.Statements.markedLabel_some (items := items.map toS3Item) (pc := pc) (finish := finish) hw
    (by simpa only [gatherLabels_transport] using hg)
  exact List.mem_map.mpr ⟨.label target, hm, rfl⟩

#print axioms resolveItems_split
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
