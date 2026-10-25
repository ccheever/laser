import S4Homes.R3.ExpressionProof.Configured
import Validator.Lower.FragmentV1.RecipeSyntax

/-!
[observed] Adapted from `Simulation/Expressions/BuilderFrame.lean`; S3 remains unchanged.
[inferred] Expression construction depends on the fresh-label counter, not
on previously emitted items. This syntactic frame law permits recursive
slices to start after a sibling's already emitted code.
-- @ref LLP 0002.003#34-producers — extract child builder runs without assuming execution correctness.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def rebase (base delta : BuildState) : BuildState := {
  items := delta.items ++ base.items
  nodes := delta.nodes ++ base.nodes
  calls := delta.calls ++ base.calls
  fresh := delta.fresh }

def Framed (action : Build α) : Prop := ∀ initial,
  action.run initial = (action.run {fresh := initial.fresh}).map
    (fun (value,delta) => (value,rebase initial delta))

theorem Framed.pure (value : α) : Framed (pure value) := by intro initial; rfl

theorem Framed.throw (error : CompileError) : Framed (throw error : Build α) := by intro initial; rfl

theorem Framed.lift (value : LowerM α) : Framed (liftM value : Build α) := by
  intro initial
  cases value <;> rfl

theorem Framed.bind {action : Build α} {next : α → Build β}
    (h : Framed action) (g : ∀ value, Framed (next value)) : Framed (action >>= next) := by
  intro initial
  change (do let (value,middle) ← action.run initial; (next value).run middle) =
    (do let (value,middle) ← action.run {fresh := initial.fresh}; (next value).run middle).map _
  rw [h initial]
  cases hh : action.run {fresh := initial.fresh} with
  | error error => rfl
  | ok pair =>
    rcases pair with ⟨value,middle⟩
    change (next value).run (rebase initial middle) = ((next value).run middle).map _
    rw [g value (rebase initial middle), g value middle]
    cases hn : (next value).run {fresh := middle.fresh} with
    | error error => simp only [rebase, hn, Except.map]
    | ok pair =>
      rcases pair with ⟨result,output⟩
      simp [rebase, hn, Except.map, List.append_assoc]

theorem Framed.ite (condition : Prop) [Decidable condition] (yes no : Build α)
    (hy : Framed yes) (hn : Framed no) : Framed (if condition then yes else no) := by
  split <;> assumption

theorem Framed.of_actionCode (action : Build Unit) (code : List Arm64.Instr)
    (h : ActionCode action code) : Framed action := by
  intro initial
  rw [h initial, h {fresh := initial.fresh}]
  simp [rebase, Except.map]

theorem Framed.emit (item : Item) : Framed (emit item) := by intro initial; rfl

theorem Framed.fresh : Framed freshLabel := by intro initial; rfl

theorem Framed.constant (r : Fin 31) (value : Addr) : Framed (FragmentV1Alloc.constant (reg r) value) :=
  Framed.of_actionCode _ _ (action_constant r value)

theorem Framed.memory (load : Bool) (size : Arm64.Size) (rt base : Fin 31) (off : Nat) :
    Framed (FragmentV1Alloc.memoryAt load size (reg rt) (reg base) off) :=
  Framed.of_actionCode _ _ (action_memoryAt load size rt base off)

theorem Framed.slot (load : Bool) (r : Fin 31) (layout : FunctionFrame) (off : Nat) :
    Framed (FragmentV1Alloc.slot load (reg r) layout off) := Framed.memory load .x r 6 _

theorem Framed.normalize (r : Arm64.Reg) (ty : Ty) : Framed (FragmentV1Alloc.normalize r ty) := by
  unfold FragmentV1Alloc.normalize
  apply Framed.ite
  · exact Framed.emit _
  · exact Framed.pure ()

theorem Framed.signed (r : Arm64.Reg) (ty : Ty) (sign : Signedness) : Framed (signedExtend r ty sign) := by
  unfold signedExtend
  apply Framed.ite
  · exact Framed.emit _
  · exact Framed.pure ()

theorem Framed.home (layout : FunctionFrame) (home : Home) :
    Framed (S4Homes.readHome nozeroWide layout home 0) :=
  Framed.of_actionCode _ _ (R3.readHome_recipe layout home)

theorem Framed.length (ctx : Context) (buffer : Name) : Framed (bufferPart ctx buffer true 0) := by
  by_cases hp : (buffer == ctx.program.entry.frameArea) = true
  · intro initial
    simp only [bufferPart, hp, ite_true]
    rfl
  · cases he : ctx.program.constants.find? (·.name == buffer) with
    | some pool =>
      simp only [bufferPart, hp, ite_false, he]
      change Framed (FragmentV1Alloc.constant (reg 0) _)
      exact Framed.constant 0 _
    | none =>
      simp only [bufferPart, hp, ite_false, he]
      change Framed (do let d ← liftM (descriptor ctx.frame buffer); FragmentV1Alloc.slot true (reg 0) ctx.frame d.lengthOffset)
      apply (Framed.lift (descriptor ctx.frame buffer)).bind
      intro d
      exact Framed.slot true 0 ctx.frame d.lengthOffset

end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
