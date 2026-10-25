import S4Homes.R3.ExpressionProof.Configured
import Validator.Lower.FragmentV1.Simulation.Contracts
import Std.Data.TreeMap.Raw.Lemmas
import Std.Data.TreeMap.Raw.WF

/-!
[observed] Adapted from `Simulation/Expressions/Window.lean`; S3 remains unchanged.
[inferred] Recursive children may resolve against enclosing expression labels.
The map must preserve every label actually gathered at the child's image offset;
this is syntactic information and imposes no execution premise.
-- @ref LLP 0002.003#34-producers — recurse through independently labelled sibling expressions.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Submap (left right : Labels) : Prop := ∀ (name : Label) (value : Nat), left[name]? = some value → right[name]? = some value

theorem Submap.refl (labels : Labels) : Submap labels labels := fun _ _ h => h

theorem Submap.trans {a b c : Labels} (h : Submap a b) (g : Submap b c) : Submap a c :=
  fun name value hv => g name value (h name value hv)

theorem gather_preserves (items : List Item) (start : Nat) (initial final : Labels) (finish : Nat)
    (hw : initial.WF) (h : gatherLabels items start initial = .ok (final,finish)) :
    final.WF ∧ Submap initial final := by
  induction items generalizing start initial with
  | nil =>
    have he : (initial,start) = (final,finish) := Except.ok.inj h
    cases he
    exact ⟨hw,Submap.refl _⟩
  | cons item rest ih =>
    cases item with
    | label name =>
      simp only [gatherLabels] at h
      split at h
      · contradiction
      · rename_i hn
        obtain ⟨hf, hs⟩ := ih start (initial.insert name start) hw.insert h
        refine ⟨hf, ?_⟩
        intro key value hv
        apply hs key value
        rw [Std.TreeMap.Raw.getElem?_insert hw]
        have hne : Ord.compare name key ≠ .eq := by
          intro eq
          have same : name = key := Std.compare_eq_eq_iff_eq.mp eq
          subst key
          rw [Std.TreeMap.Raw.contains_eq_isSome_getElem? hw, hv] at hn
          exact hn rfl
        simp only [hne, ite_false, hv]
    | instruction i | branch link target | branchCond cond target | compareBranch width nz reg target | adr reg target =>
      simp only [gatherLabels] at h
      split at h
      · exact ih (start+4) initial hw h
      · contradiction

/-- Actual local label gathering, embedded in a possibly larger resolver. -/
def LabelsAt (items : List Item) (start finish : Nat) (code : Labels) : Prop :=
  ∃ initial final, initial.WF ∧ gatherLabels items start initial = .ok (final,finish) ∧ Submap final code

/-- Generalized only in its label resolver; all builder and image-slice
hypotheses are the same syntactic evidence required by ExpressionSlice. -/
def ActionSlice (image : Image) (action : Build Unit) (start finish : Nat) : Prop :=
  ∃ (fresh : Nat) (output : BuildState) (code all : Labels) (instructions : List Arm64.Instr),
    action.run {fresh} = .ok ((),output) ∧
    LabelsAt output.items.reverse start finish code ∧
    withPools code image.poolOffsets = .ok all ∧
    resolveItems code all output.items.reverse start = .ok instructions ∧
    start % 4 = 0 ∧ start+4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (start/4)).take instructions.length = instructions

/-- A slice with an explicit shared resolver, for relating a branch to its label. -/
def ActionSliceAt (image : Image) (code all : Labels) (action : Build Unit) (start finish : Nat) : Prop :=
  ∃ (fresh : Nat) (output : BuildState) (instructions : List Arm64.Instr),
    action.run {fresh} = .ok ((),output) ∧ LabelsAt output.items.reverse start finish code ∧
    withPools code image.poolOffsets = .ok all ∧
    resolveItems code all output.items.reverse start = .ok instructions ∧
    start % 4 = 0 ∧ start+4*instructions.length ≤ 4*image.codeWords ∧
    (image.intentions.drop (start/4)).take instructions.length = instructions

theorem ActionSliceAt.forget (image : Image) (code all : Labels) (action : Build Unit) (start finish : Nat)
    (h : ActionSliceAt image code all action start finish) : ActionSlice image action start finish := by
  obtain ⟨fresh,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩ := h
  exact ⟨fresh,output,code,all,instructions,hb,hg,hp,hr,ha,hn,hs⟩

theorem ActionSlice.fix (image : Image) (action : Build Unit) (start finish : Nat)
    (h : ActionSlice image action start finish) : ∃ code all, ActionSliceAt image code all action start finish := by
  obtain ⟨fresh,output,code,all,instructions,hb,hg,hp,hr,ha,hn,hs⟩ := h
  exact ⟨code,all,fresh,output,instructions,hb,hg,hp,hr,ha,hn,hs⟩

def Slice (image : Image) (ctx : Context) (depth : Nat) (expr : Expr) (start finish : Nat) : Prop :=
  ActionSlice image (ExpressionProof.expression ctx depth expr) start finish

theorem Slice.of_shared (image : Image) (ctx : Context) (depth : Nat) (expr : Expr) (start finish : Nat)
    (h : ExpressionSlice image ctx depth expr start finish) : Slice image ctx depth expr start finish := by
  obtain ⟨fresh, output, code, all, instructions, hb, hg, hp, hr, ha, hn, hs⟩ := h
  exact ⟨fresh,output,code,all,instructions,hb,⟨{},code,Std.TreeMap.Raw.WF.emptyc,hg,Submap.refl _⟩,
    hp,hr,ha,hn,hs⟩

#print axioms gather_preserves
#print axioms Slice.of_shared
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
