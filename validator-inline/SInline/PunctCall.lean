import SInline.PunctEval
import SInline.PureCall
import SInline.EmitSites

-- @ref LLP 0002.003#118-s4-the-route — the literal punctuation helper instantiates the generic snapshot/alpha/return construct once.
namespace SInline.Punct
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple Sites
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def readonly : List Name := S4Shape.V2.shapeScan.locals.map (·.name) |>.filter (· != "$callResult377")
def parameters (c next : BitVec 8) : Hoare.Symbolic.Env :=
  [("c@5734",.bits .w8 c),("next@5741",.bits .w8 next)]
def items (c next : BitVec 8) : List Snapshots.Item :=
  Arguments.bindValues punct00Plan.snapshots [.bits .w8 c,.bits .w8 next]

theorem types : ∀ decl ∈ LaserFragment.fn_951.locals,
    (inlineScan.locals.find? (·.name == punct00Plan.name decl.name)).map (·.ty) = some decl.ty := by decide +kernel

theorem writable : ∀ n, n ∉ LaserFragment.fn_951.params.flatMap paramNames → punct00Plan.name n ∉ readonly := by
  apply Plan.writable
  · decide +kernel
  · intro value member
    apply distinct_take punct00Plan.privatePrefix value 5 (by decide +kernel)
    have checked : ∀ value ∈ readonly,
        value.toList.take 5 ≠ punct00Plan.privatePrefix.toList.take 5 := by decide +kernel
    exact checked value member

private theorem parameter_types (c next : BitVec 8) : ∀ pair ∈ parameters c next,
    ∃ decl ∈ LaserFragment.fn_951.locals, decl.name = pair.1 ∧ decl.ty.accepts pair.2 = true := by
  intro pair member
  simp only [parameters,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl
  · exact ⟨LaserFragment.fn_951.locals[0],by simp [LaserFragment.fn_951],rfl,rfl⟩
  · exact ⟨LaserFragment.fn_951.locals[1],by simp [LaserFragment.fn_951],rfl,rfl⟩

private theorem item_names (c next : BitVec 8) : (items c next).map (·.name) = punct00Plan.snapshots.map Prod.fst :=
  Arguments.bind_names _ _ rfl

private theorem item_values (c next : BitVec 8) :
    (items c next).map (fun i => (i.name,i.value)) = Alpha.renameEnv punct00Plan.name (parameters c next) := by
  rw [items,Arguments.bind_values]
  rfl

theorem inline_call (a : EntryInput) (caller : Config) (c next : BitVec 8)
    (shape : caller.frame.bindings.map (·.decl) = inlineScan.locals)
    (distinct : CellDistinct caller.frame)
    (arguments : ∀ item ∈ items c next,
      Showcase.FragmentV1.eval caller.frame caller.state item.expression = .ok item.value) :
    ∃ final, Checked inlineProgram a punct00.expanded caller .normal [] final ∧ final.frame = caller.frame ∧
      LocalEffect caller.frame readonly caller.state final.state ∧
      final.frame.read final.state "$callResult377" = .ok (u32 (punctCode c.toNat next.toNat)) := by
  obtain ⟨env,executed⟩ := punct_exec c next
  have declarations := declarations_of_types _ _ _ types
  rw [←shape] at declarations
  have destination : ∃ decl, (caller.frame.bindings.map (·.decl)).find? (·.name == "$callResult377") = some decl ∧
      decl.ty.accepts (u32 (punctCode c.toNat next.toNat)) = true := by
    rw [shape]
    exact ⟨⟨"$callResult377",.int .w32 .unsigned .machine,"$callResult377"⟩,by rfl,by rfl⟩
  have snapshotCode : punct00.expanded = callCode (items c next)
      (_root_.returnsTo ["$callResult377"] (Alpha.statement punct00Plan.name id LaserFragment.fn_951.body) .skip) := by
    rw [punct00_expansion]
    exact Arguments.code_with punct00Plan.snapshots [.bits .w8 c,.bits .w8 next]
      (_root_.returnsTo ["$callResult377"] (Alpha.statement punct00Plan.name id LaserFragment.fn_951.body) .skip) rfl
  rw [snapshotCode]
  apply Pure.single_call inlineProgram a caller punct00Plan.name id LaserFragment.fn_951.locals
    (LaserFragment.fn_951.params.flatMap paramNames) readonly LaserFragment.fn_951.body "$callResult377"
    (parameters c next) [] env (u32 (punctCode c.toNat next.toNat)) (items c next)
    punct00_names declarations writable
  · simpa only [List.append_nil,parameters] using executed
  · exact punct00_returns
  · exact destination
  · decide +kernel
  · intro item member n hn
    rw [item_names]
    exact punct00_snapshots_fresh _ (Arguments.member_pair member) n hn
  · rw [item_names]; exact punct00_snapshots_unique
  · exact arguments
  · exact Arguments.typed_from_parameters _ _ _ _ _ _ shape (item_values c next) (parameter_types c next) types
  · exact item_values c next
  · simp [Alpha.renameEnv,Inputs]
  · simp [Alpha.renameEnv,Inputs]
  · rw [item_names]
    decide +kernel
  · exact distinct

#print axioms inline_call
end SInline.Punct
