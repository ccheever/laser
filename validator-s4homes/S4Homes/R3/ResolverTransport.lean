import S4Homes.R3.Resolution

/-!
[observed] The executable allocator and S3 certificate use distinct symbolic
item datatypes with identical resolvers. This representation transports S3's
label/slice facts without asserting its legacy program recipe certificate.
-- @ref LLP 0002.003#118-s4-the-route — reuse unchanged resolution after varying scalar recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1

@[simp] def toS3Item : Encode.Item → Certificate.Item
  | .label name => .label name
  | .instruction i => .instruction i
  | .branch link target => .branch link target
  | .branchCond condition target => .branchCond condition target
  | .compareBranch width nonzero reg target => .compareBranch width nonzero reg target
  | .adr reg target => .adr reg target

def toS3Node (node : FragmentV1Alloc.SymbolicNode) : Certificate.SymbolicNode :=
  ⟨node.function, node.path, node.source, node.startLabel, node.endLabel,
    node.returnLabel, node.breakLabel, node.continueLabel⟩

theorem gatherLabels_transport (items : List Encode.Item) (pc : Nat) (labels : FragmentV1Alloc.Labels) :
    Certificate.gatherLabels (items.map toS3Item) pc labels = FragmentV1Alloc.gatherLabels items pc labels := by
  induction items generalizing pc labels with
  | nil => rfl
  | cons item items ih =>
    cases item <;> simp only [List.map_cons, toS3Item, Certificate.gatherLabels, FragmentV1Alloc.gatherLabels]
    all_goals split <;> first | exact ih _ _ | rfl

theorem resolveItem_transport (item : Encode.Item) (pc : Nat) (code all : FragmentV1Alloc.Labels) :
    Certificate.resolveItem code all pc (toS3Item item) = FragmentV1Alloc.resolveItem code all pc item := by
  cases item <;> rfl

theorem resolveItems_transport (items : List Encode.Item) (pc : Nat) (code all : FragmentV1Alloc.Labels) :
    Certificate.resolveItems code all (items.map toS3Item) pc = FragmentV1Alloc.resolveItems code all items pc := by
  induction items generalizing pc with
  | nil => rfl
  | cons item items ih =>
    simp only [List.map_cons, Certificate.resolveItems, FragmentV1Alloc.resolveItems, resolveItem_transport]
    cases resolved : FragmentV1Alloc.resolveItem code all pc item with
    | error message => rfl
    | ok value =>
      cases value with
      | none => exact ih pc
      | some instruction => simp only [bind, Except.bind, ih]

theorem itemBytes_transport (items : List Encode.Item) :
    Certificate.itemBytes (items.map toS3Item) = FragmentV1Alloc.itemBytes items := by
  induction items with
  | nil => rfl
  | cons item items ih => cases item <;> simp [Certificate.itemBytes, FragmentV1Alloc.itemBytes, ih]

theorem resolveNode_transport (labels : FragmentV1Alloc.Labels) (node : FragmentV1Alloc.SymbolicNode) :
    Certificate.resolveNode labels (toS3Node node) = FragmentV1Alloc.resolveNode labels node := rfl

/-- S3's label-gathering proof, transported rather than re-proved. -/
theorem gatherLabels_mark (before suffix : List Encode.Item) (name : String)
    (labels : FragmentV1Alloc.Labels) (bytes : Nat)
    (h : FragmentV1Alloc.gatherLabels (before ++ .label name::suffix) 0 {} = .ok (labels, bytes)) :
    labels[name]? = some (FragmentV1Alloc.itemBytes before) := by
  have mapped : Certificate.gatherLabels
      (before.map toS3Item ++ .label name::suffix.map toS3Item) 0 {} = .ok (labels, bytes) := by
    simpa only [← gatherLabels_transport, List.map_append, List.map_cons, toS3Item] using h
  simpa only [itemBytes_transport] using Simulation.Frames.gatherLabels_mark
    (before.map toS3Item) (suffix.map toS3Item) name labels bytes mapped

/-- The complete S3 contiguous resolved-instruction slice theorem. -/
theorem resolved_instruction_slice (image : Image) (labels all : FragmentV1Alloc.Labels)
    (before suffix : List Encode.Item) (instructions : List Arm64.Instr)
    (h : FragmentV1Alloc.resolveItems labels all
      (before ++ instructions.map Encode.Item.instruction ++ suffix) 0 = .ok image.intentions) :
    ∃ front tail, image.intentions = front ++ instructions ++ tail ∧
      4 * front.length = FragmentV1Alloc.itemBytes before := by
  have mapped : Certificate.resolveItems labels all
      (before.map toS3Item ++ instructions.map Certificate.Item.instruction ++ suffix.map toS3Item) 0 =
        .ok image.intentions := by
    simpa only [← resolveItems_transport, List.map_append, List.map_map, Function.comp_def, toS3Item] using h
  obtain ⟨front, tail, _, _, whole, length⟩ := Simulation.Frames.resolved_instruction_slice
    image labels all (before.map toS3Item) (suffix.map toS3Item) instructions mapped
  exact ⟨front, tail, whole, by simpa only [itemBytes_transport] using length⟩

#print axioms gatherLabels_transport
#print axioms resolveItems_transport
#print axioms resolved_instruction_slice
end Validator.Lower.FragmentV1.S4Homes.R3
