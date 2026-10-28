import SInline.RootDeclarationCalls
import SInline.Helpers
import S4Shape.V2.RootJoint.CallsDeclarationPrepared

-- @ref LLP 0002.003#118-s4-the-route — prepare the unchanged declaration helper under the actual inline root frame.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit Snapshot Structural
open Snapshot.Declaration
open S4Shape.Callee (CallSetup Invocation)
open S4Shape.V2.RootJoint.CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
abbrev DeclarationAt := S4Shape.V2.RootJoint.SnapshotCopy.Declaration.DeclarationAt

theorem declaration_at_refines : S4Shape.Callee.FunctionRefines inlineProgram LaserFragment.fn_948 LaserFragment.fn_948
    (DeclarationAt begin finish) (fun _ _ _ => False) [] := by
  intro af av c d pre entries same contract pools
  exact Helpers.declaration_refines af av c d ⟨begin,finish,pre⟩ entries same contract pools

theorem declaration_setup (a : EntryInput) (s : LexState) (count base begin finish : Nat)
    (c d : Config) (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (argsF : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (argsV : Inputs d (declArgsEnv begin finish))
    (todoF : c.todo = .stmt declarationCall :: restF) (todoV : d.todo = .stmt callV :: restV) :
    Nonempty (ScalarEntries.ScalarSetup inlineProgram LaserFragment.fn_948 "$callResult123" (DeclarationAt begin finish) a c d) := by
  have liveF := current.2.1
  have source := RootSplit.Snapshot.root_source current.1
  obtain ⟨bf,destinationF,declF⟩ := Hoare.binding_of_decl liveF.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "$callResult123") =
      some ⟨"$callResult123",.bool,"$callResult123"⟩ from rfl)
  obtain ⟨bv,destinationV,declV⟩ := Hoare.binding_of_decl liveV.shape
    (show inlineRoot.locals.find? (·.name == "$callResult123") =
      some ⟨"$callResult123",.bool,"$callResult123"⟩ from rfl)
  have readF0 := argsF ("$callArgument121",u64 begin) (by simp)
  have readF1 := argsF ("$callArgument122",u64 finish) (by simp)
  have readV0 := argsV ("pos@5780",u64 begin) (by simp [declArgsEnv])
  have readV1 := argsV ("end@5725",u64 finish) (by simp [declArgsEnv])
  let parentF := {c with todo := restF}
  let parentV := {d with todo := restV}
  let baseF := {declCallee a parentF "$callResult123" begin finish with todo := []}
  let baseV := {declCallee a parentV "$callResult123" begin finish with todo := []}
  have rankF : 0 < callRank parentF.frame.function := by rw [liveF.function]; decide
  have rankV : 0 < callRank parentV.frame.function := by rw [liveV.function]; decide
  have callersF : ∀ caller ∈ parentF.callers, 0 < callRank caller.frame.function := by
    simp [parentF,current.2.2.1]
  have callersV : ∀ caller ∈ parentV.callers, 0 < callRank caller.frame.function := by
    have noCallers : d.callers = [] := pair.callers
    simp [parentV,noCallers]
  let frozen : CallSetup lexerS3 LaserFragment.fn_948 c baseF :=
    ⟨["$callResult123"],"declaration",[.buffer "b",.value (.local "$callArgument121"),.value (.local "$callArgument122")],
      ⟨"lexer.lsr",229,38,[]⟩,restF,todoF,rfl,
      decl_call_prepared a parentF "$callResult123" "$callArgument121" "$callArgument122" begin finish
        destinationF (congrArg Local.ty declF) readF0 readF1 source (fun b hb => (liveF.bounds b hb).1) rankF callersF⟩
  let variant : CallSetup inlineProgram LaserFragment.fn_948 d baseV :=
    ⟨["$callResult123"],"declaration",[.buffer "b",.value (.local "pos@5780"),.value (.local "end@5725")],
      ⟨"lexer.lsr",229,38,[]⟩,restV,todoV,rfl,
      S4Shape.Callee.decl_prepare_from_buffer inlineProgram (by rfl) a parentV "$callResult123"
        "pos@5780" "end@5725" begin finish destinationV (congrArg Local.ty declV) readV0 readV1
        ((pair.buffers "b" (by simp)).symm.trans source.2) pair.bufferDistinct
        (fun b hb => (liveV.bounds b hb).1) rankV callersV⟩
  have readyF : FrameReady LaserFragment.fn_948 baseF :=
    decl_ready a parentF "$callResult123" begin finish liveF.fresh rankF callersF
  have readyV : FrameReady LaserFragment.fn_948 baseV :=
    decl_ready a parentV "$callResult123" begin finish liveV.fresh rankV callersV
  have pre : DeclarationAt begin finish a (withCallers [] baseF) :=
    ⟨⟨rfl,ready_callers readyF (by simp)⟩,decl_source (dst := "$callResult123") source,
      ordered,bound,decl_inputs a parentF "$callResult123" begin finish⟩
  have formals : ∀ name ∈ LaserFragment.fn_948.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    intro name member
    change name ∈ ["start@2849","limit@2862"] at member
    rcases List.mem_cons.mp member with rfl|member
    · exact (decl_inputs a parentF "$callResult123" begin finish ("start@2849",u64 begin) (by simp [Snapshot.Declaration.first,Snapshot.Declaration.last])).trans
        (decl_inputs a parentV "$callResult123" begin finish ("start@2849",u64 begin) (by simp [Snapshot.Declaration.first,Snapshot.Declaration.last])).symm
    · have eq := List.mem_singleton.mp member
      subst name
      exact (decl_inputs a parentF "$callResult123" begin finish ("limit@2862",u64 finish) (by simp [Snapshot.Declaration.first,Snapshot.Declaration.last])).trans
        (decl_inputs a parentV "$callResult123" begin finish ("limit@2862",u64 finish) (by simp [Snapshot.Declaration.first,Snapshot.Declaration.last])).symm
  have buffers : ∀ spec, Param.buffer spec ∈ LaserFragment.fn_948.params →
      baseF.frame.buffer spec.name = baseV.frame.buffer spec.name := by
    intro spec member
    have eq : spec = ⟨"b","u8",false⟩ := by simpa [LaserFragment.fn_948] using member
    subst spec
    rfl
  have poolsF := root_pools current.1
  have poolsV := RootScalarResources.paired_pools current.1 pair
  let entries := ScalarEntries.scalar_entries frozen variant readyF readyV rfl pair.bufferDistinct formals buffers
    (RootScalarResources.constants frozen variant poolsF poolsV) (RootScalarResources.public_equal frozen variant pair)
  have same := RootScalarResources.same frozen variant pair
  have calleePools := variant.pools poolsV
  let entry : Invocation inlineProgram LaserFragment.fn_948 LaserFragment.fn_948 (DeclarationAt begin finish) :=
    ⟨a,a,withCallers [] baseF,withCallers [] baseV,pre,entries,same,?_,calleePools⟩
  · exact ⟨⟨baseF,baseV,frozen,variant,rfl,rfl,readyF,readyV,entry,rfl,rfl,rfl,rfl⟩⟩
  · change InputContract inlineProgram a baseV.state.mem
    rw [variant.memory.1]
    rw [Helpers.interface.contract]
    exact contract_of_public source pair.memory

#print axioms declaration_setup
end SInline.RootDeclaration
