/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/EntryScope.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicLowering
import S4Homes.Recipe.R4Rows

/-!
[inferred] The actual inline entry preparation is a 36-word prefix with no
public accesses. Root-node metadata pins the prefix independently of a chosen
EntrySyntax witness.
-- @ref LLP 0002.003#118-s4-the-route — strengthen the actual source ingress without changing its caller interface.
-/
namespace SClean.Split.Values.Source.EntryScope
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def free : Arm64.Instr → Bool
  | .memory _ _ _ base _ => decide (base.toNat = 6 ∨ base.toNat = 16)
  | _ => true

theorem free_path (frame code : Addr) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (checked : instructions.all free = true) : PublicScope.Path frame code instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    refine ⟨?_,ih (Word.exec instruction source) checked.2⟩
    cases instruction with
    | memory load size rt base address =>
      have exempt : base.toNat = 6 ∨ base.toNat = 16 := of_decide_eq_true checked.1
      simp only [PublicScope.Primitive,exempt,↓reduceIte]
    | _ => trivial

def rootNodes : Bool := SInline.inlineRecipeImage.nodes.all (fun node =>
  if node.function == "lex_spans" && node.path.isEmpty && (match node.source with | .statement _ => true | _ => false)
  then decide (node.code.startByte = 144) else true)

theorem root_nodes_checked : rootNodes = true := by decide +kernel

theorem prefix_checked : (SInline.inlineRecipeImage.intentions.take 36).all free = true := by
  rw [←InstanceCheck.source_code_eq]
  decide +kernel

theorem preparation_length (entry : S4Homes.R4.EntrySyntax SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage) :
    (S4Homes.R4.preparationCode entry.homes).length = 36 := by
  have checked := List.all_eq_true.mp root_nodes_checked entry.node entry.nodeMember
  have function : entry.node.function = "lex_spans" := entry.nodeFunction.trans entry.rootName
  rw [function,entry.nodePath,entry.nodeSource] at checked
  change decide (entry.node.code.startByte = 144) = true at checked
  have address := of_decide_eq_true checked
  have start := entry.nodeStart
  omega

theorem preparation_path (entry : S4Homes.R4.EntrySyntax SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage)
    (frame code : Addr) (source : FragmentV1Machine.State) :
    PublicScope.Path frame code (S4Homes.R4.preparationCode entry.homes) source := by
  have length := preparation_length entry
  obtain ⟨rest,instructions⟩ := entry.instructions
  have prefixEq : SInline.inlineRecipeImage.intentions.take 36 = S4Homes.R4.preparationCode entry.homes := by
    rw [←length,instructions,List.take_left]
  apply free_path frame code _ source
  rw [←prefixEq]
  exact prefix_checked

#print axioms preparation_path
end SClean.Split.Values.Source.EntryScope
