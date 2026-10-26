import S4Shape.V2.RootJoint.CallsRootResources
import S4Shape.V2.Prep.TrimEntry

-- @ref LLP 0002.003#118-s4-the-route — prepare the actual trim call and isolate its two read-only activations without mapping the suspended root frame.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootPhysical
open S4Shape.Callee (CallSetup Invocation)
open CallsReadTransport
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def TrimAt (begin finish : Nat) (a : EntryInput) (c : Config) : Prop :=
  Entry LaserFragment.fn_950 c c ∧ Source a c ∧ begin ≤ finish ∧ finish ≤ a.n ∧
    Inputs c [("begin@4967",u64 begin),("finish@4980",u64 finish)]

theorem trimmed_at_refines : S4Shape.Callee.FunctionRefines shapeProgram LaserFragment.fn_950 LaserFragment.fn_950
    (TrimAt begin finish) (fun _ _ _ => False) [] := by
  intro af av c d pre entries same contract pools
  exact trimmed_refines af av c d ⟨begin,finish,pre⟩ entries same contract pools

theorem trimmed_setup (a : EntryInput) (s : LexState) (count physical next : Nat)
    (previous : Option (List Nat)) (c d : Config) (ordered : s.base ≤ physical) (bound : physical ≤ a.n)
    (ready : RootPhysical.Ready a s count
      [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] c)
    (pair : Stages.StatePair a (.header previous) c d)
    (inputs : Inputs d ([("next@5638",u64 next),("physical_end@5453",u64 physical)] ++ RootPhysical.env a s count))
    (todoF : c.todo = .stmt RootPhysical.trimCall :: restF)
    (todoV : d.todo = .stmt Physical.trimCall :: restV) :
    Nonempty (ScalarSetup LaserFragment.fn_950 "$callResult69" (TrimAt s.base physical) a c d) := by
  have liveF := ready.1.2.1
  have source := RootPhysical.root_source ready.1.1
  obtain ⟨bf,destinationF,declF⟩ := Hoare.binding_of_decl liveF.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "$callResult69") =
      some ⟨"$callResult69",.int .w64 .unsigned .size,"$callResult69"⟩ from rfl)
  obtain ⟨bv,destinationV,declV⟩ := Hoare.binding_of_decl pair.live.shape
    (show shapeRoot.locals.find? (·.name == "$callResult69") =
      some ⟨"$callResult69",.int .w64 .unsigned .size,"$callResult69"⟩ from rfl)
  have readF0 := ready.2 ("$callArgument67",u64 s.base) (by simp)
  have readF1 := ready.2 ("$callArgument68",u64 physical) (by simp)
  have readV0 := inputs ("s@5117.base",u64 s.base) (by simp [RootPhysical.env,LexState.values])
  have readV1 := inputs ("physical_end@5453",u64 physical) (by simp)
  let parentF := {c with todo := restF}
  let parentV := {d with todo := restV}
  let baseF := {trimmedCallee .trim a parentF "$callResult69" s.base physical with todo := []}
  let baseV := {trimmedCallee .trim a parentV "$callResult69" s.base physical with todo := []}
  have rankF : 0 < callRank parentF.frame.function := by rw [liveF.function]; decide
  have rankV : 0 < callRank parentV.frame.function := by rw [pair.live.function]; decide
  have callersF : ∀ caller ∈ parentF.callers, 0 < callRank caller.frame.function := by
    simp [parentF,ready.1.2.2.1]
  have callersV : ∀ caller ∈ parentV.callers, 0 < callRank caller.frame.function := by
    simp [parentV,pair.callers]
  let frozen : CallSetup lexerS3 LaserFragment.fn_950 c baseF :=
    ⟨["$callResult69"],"trimmed_end",[.buffer "b",.value (.local "$callArgument67"),.value (.local "$callArgument68")],
      ⟨"lexer.lsr",215,15,[]⟩,restF,todoF,rfl,
      trimmed_call_prepared .trim a parentF "$callResult69" "$callArgument67" "$callArgument68" s.base physical
        destinationF (congrArg Local.ty declF) readF0 readF1 source (fun b hb => (liveF.bounds b hb).1) rankF callersF⟩
  let variant : CallSetup shapeProgram LaserFragment.fn_950 d baseV :=
    ⟨["$callResult69"],"trimmed_end",[.buffer "b",.value (.local "s@5117.base"),.value (.local "physical_end@5453")],
      ⟨"lexer.lsr",215,15,[]⟩,restV,todoV,rfl,
      S4Shape.Callee.trimmed_prepare_from_buffer shapeProgram .trim (by rfl) a parentV "$callResult69"
        "s@5117.base" "physical_end@5453" s.base physical destinationV (congrArg Local.ty declV) readV0 readV1
        ((pair.buffers "b" (by simp)).symm.trans source.2) pair.bufferDistinct
        (fun b hb => (pair.live.bounds b hb).1) rankV callersV⟩
  have readyF : FrameReady LaserFragment.fn_950 baseF :=
    trimmed_ready .trim a parentF "$callResult69" s.base physical liveF.fresh rankF callersF
  have readyV : FrameReady LaserFragment.fn_950 baseV :=
    trimmed_ready .trim a parentV "$callResult69" s.base physical pair.live.fresh rankV callersV
  have pre : TrimAt s.base physical a (withCallers [] baseF) :=
    ⟨⟨rfl,ready_callers readyF (by simp)⟩,trimmed_source (dst := "$callResult69") .trim source,
      ordered,bound,trimmed_inputs .trim a parentF "$callResult69" s.base physical⟩
  have formals : ∀ name ∈ LaserFragment.fn_950.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    intro name member
    change name ∈ ["begin@4967","finish@4980"] at member
    rcases List.mem_cons.mp member with rfl|member
    · exact (trimmed_inputs .trim a parentF "$callResult69" s.base physical ("begin@4967",u64 s.base) (by simp [TrimHelper.first,TrimHelper.last])).trans
        (trimmed_inputs .trim a parentV "$callResult69" s.base physical ("begin@4967",u64 s.base) (by simp [TrimHelper.first,TrimHelper.last])).symm
    · have eq := List.mem_singleton.mp member
      subst name
      exact (trimmed_inputs .trim a parentF "$callResult69" s.base physical ("finish@4980",u64 physical) (by simp [TrimHelper.first,TrimHelper.last])).trans
        (trimmed_inputs .trim a parentV "$callResult69" s.base physical ("finish@4980",u64 physical) (by simp [TrimHelper.first,TrimHelper.last])).symm
  have buffers : ∀ spec, Param.buffer spec ∈ LaserFragment.fn_950.params →
      baseF.frame.buffer spec.name = baseV.frame.buffer spec.name := by
    intro spec member
    have eq : spec = ⟨"b","u8",false⟩ := by simpa [LaserFragment.fn_950] using member
    subst spec
    rfl
  have poolsF := root_pools ready.1.1
  have poolsV := paired_root_pools ready.1.1 pair
  let entries := scalar_entries frozen variant readyF readyV rfl pair.bufferDistinct formals buffers
    (call_constants frozen variant poolsF poolsV) (call_public frozen variant pair)
  have same := call_same frozen variant pair
  have calleePools := variant.pools poolsV
  let entry : Invocation shapeProgram LaserFragment.fn_950 LaserFragment.fn_950 (TrimAt s.base physical) :=
    ⟨a,a,withCallers [] baseF,withCallers [] baseV,pre,entries,same,?_,calleePools⟩
  · exact ⟨⟨baseF,baseV,frozen,variant,rfl,rfl,readyF,readyV,entry,rfl,rfl,rfl,rfl⟩⟩
  · change InputContract shapeProgram a baseV.state.mem
    rw [variant.memory.1]
    exact (input_contract_eq a d.state.mem).mp (contract_of_public source pair.memory)

#print axioms trimmed_setup
end S4Shape.V2.RootJoint.Physical
