import SInline.RootDeclarationCode
import SInline.RootEmitPair
import SInline.RootRead
import S4Shape.V2.RootJoint.CallsEmitFamilies

-- @ref LLP 0002.003#118-s4-the-route — instantiate the single cloned emit rule at the root declaration fallback and retain its old joint postcondition.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit Snapshot Structural S4Shape.EmitProof Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def EmitPost (a : EntryInput) (s : LexState) (count paid base : Nat) (c d t u : Config) : Prop :=
  Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect inlineRoot d u (rootWrites a) ∧
  Current a t (emitted s) count ∧ IndentStack a t a.scratch count paid ∧
  Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
  Keeps manualKeep c t ∧ Keeps manualKeep d u

 theorem emit_call (a : EntryInput) (c d : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid) (credit : Credit a s.ntok 1)
    (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d)
    (arguments : Inputs c [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
      ("$callArgument164",u64 s.base),("$callArgument165",u64 1)]) :
    ∃ t u, Checked lexerS3 a fbCall c .normal [] t ∧ Checked inlineProgram a fallbackCall d .normal [] u ∧
      EmitPost a s count paid base c d t u := by
  let cf := {c with todo := .stmt fbCall::c.todo}
  let dv := {d with todo := .stmt fallbackCall::d.todo}
  have rootState : Inputs d (s.values "s@5117") := RootRead.inputs
    (CallsEmitFamilies.state_inputs current pair (by intro n hn; exact List.mem_append_left _ hn))
  have stateV : Inputs dv (s.values "s@5117") := rootState
  have baseV := stateV ("s@5117.base",u64 s.base) (by simp [LexState.values])
  have bounds : EmitBounds a s 6 s.base s.base 1 1 :=
    ⟨current.1.1.1.1,current.1.1.1.2.2.1,current.2.2.2.1,credit,by decide,Nat.le_refl _,
      current.2.2.2.1.2.2.2.2.1,by decide,by omega,fun _ => Nat.le_refl _⟩
  obtain ⟨t,u,pathF,pathV,after,paired,effectF,effectV,keepF,keepV,tailF,tailV⟩ :=
    RootEmitPair.call emit01 emit01Certificate emit01_arguments rfl a cf dv s count
      (current_todo current _) (AttributeStep.pair_todo pair _ _) (Split.live_todo live _)
      "$callArgument162" "$callArgument163" "$callArgument164" "$callArgument165" ⟨"lexer.lsr",239,9,[]⟩
      6 s.base s.base 1 1 bounds stateV arguments rfl baseV baseV rfl rfl rfl
  have afterStack := stack_after_token current.1 effectF after.2.2.2.2.2.1.1 stack
  have protectedNames : ∀ n ∈ manualKeep, n ∈ S4Shape.V2.shapeRoot.locals.map (·.name) := by decide +kernel
  refine ⟨t,u,⟨pathF.count,.normal pathF.steps tailF pathF.effect.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV effectV.2.1,pathV.safe,pathV.immutable⟩,
    pathF.effect,effectV,after,afterStack,paired,?_,?_⟩
  · intro n hn
    exact keepF n (by simpa using (List.mem_filter.mp hn).2)
  · intro n hn
    exact keepV n (protectedNames n hn) (by simpa using (List.mem_filter.mp hn).2)

#print axioms emit_call
end SInline.RootDeclaration
