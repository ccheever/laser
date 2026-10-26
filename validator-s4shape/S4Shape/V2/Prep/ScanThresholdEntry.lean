import S4Shape.V2.Prep.PunctEntry
import S4Shape.Callee.LiteWireLeaves
import Validator.Showcase.LexerLeaf.Scanners.ThresholdInvoke

-- @ref LLP 0002.003#118-s4-the-route — construct the unchanged threshold helper's actual repaired entry from one initialized source scalar, with no numeric admission bound.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

 theorem threshold_prepare_program (lookup : q.function "threshold_digit" = .ok LaserFragment.fn_937) :
    prepareCall q c dst "threshold_digit" args = prepareCall lexerS3 c dst "threshold_digit" args := by
  simp only [prepareCall,lookup,show lexerS3.function "threshold_digit" = .ok LaserFragment.fn_937 from rfl]

 theorem threshold_argument_of_prepared
    (prepared : prepareCall lexerS3 c [dst] "threshold_digit" [.value (.local arg)] = .ok entered) :
    ∃ index : BitVec 64, c.frame.read c.state arg = .ok (.bits .w64 index) := by
  obtain ⟨actual,frame,state,result,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect lexerS3 c entered
    [dst] "threshold_digit" [.value (.local arg)] prepared
  have same : actual = LaserFragment.fn_937 := Except.ok.inj
    (lookup.symm.trans (show lexerS3.function "threshold_digit" = .ok LaserFragment.fn_937 from rfl))
  subst actual
  have same := Except.ok.inj (allocated.symm.trans (threshold_allocate c.state))
  cases same
  change (prepareArg c.frame _ (.value "i@265") (.value (.local arg)) >>= fun after_ =>
    prepareArgs c.frame after_ [] []) = .ok result at arguments
  obtain ⟨after_,valueArg,done⟩ := bind_ok.mp arguments
  cases Frames.argumentTransfer c.frame _ after_ _ _ valueArg with
  | value name expr value newState unsupplied evaluated written =>
    obtain ⟨binding,found,typed,stateEq⟩ := Statements.write_effect written
    have formal : binding = ⟨⟨"i@265",.int .w64 .unsigned .size,"i@265"⟩,c.state.nextCell,c.state.nextCell⟩ :=
      Except.ok.inj found.symm
    subst binding
    cases value with
    | bits width index => cases width <;> try {cases typed}; exact ⟨index,evaluated⟩
    | bool | lane128 => cases typed

 theorem threshold_prepared_pair_of_sync {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "threshold_digit" = .ok LaserFragment.fn_937)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (pool : Pool i.af c) (rank : 0 < callRank caller.name)
    (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (arg dst : Name) (index : BitVec 64) (bd : Binding)
    (read : c.frame.read c.state arg = .ok (.bits .w64 index))
    (destination : c.frame.binding dst = .ok bd) (typed : bd.decl.ty = .int .w8 .unsigned .machine)
    (pending : c.todo = .stmt (.call [dst] "threshold_digit" [.value (.local arg)] site) :: restF) :
    ∃ setup : PreparedPair q LaserFragment.fn_937 LaserFragment.fn_937 LiteWire.ThresholdPre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo := by
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  obtain ⟨ba,binding⟩ := read_binding read
  obtain ⟨baV,bindingV⟩ := sync_binding_exists i paired binding
  obtain ⟨bdV,destinationV⟩ := sync_binding_exists i paired destination
  have shape := liveF.shape.trans liveV.shape.symm
  have decl : bd.decl = bdV.decl := by
    simpa only [destination,destinationV,Except.map,Except.ok.injEq] using binding_declarations_equal shape dst
  have typedV : bdV.decl.ty = .int .w8 .unsigned .machine := by rw [←decl]; exact typed
  have liveSource : Scanners.Live c := ⟨fun b member => (liveF.bounds b member).1,liveF.fresh,
    by rw [liveF.function]; exact rank,
    fun saved member => Nat.lt_trans rank (liveF.callers saved member)⟩
  have liveTarget : Scanners.Live d := ⟨fun b member => (liveV.bounds b member).1,liveV.fresh,
    by rw [liveV.function]; exact rank,
    fun saved member => Nat.lt_trans rank (liveV.callers saved member)⟩
  let parentF := {c with todo := restF}
  let parentV := {d with todo := tail ++ i.variant.todo}
  let baseF := thresholdCallee parentF dst index
  let baseV := thresholdCallee parentV dst index
  let frozen : CallSetup lexerS3 LaserFragment.fn_937 c baseF :=
    ⟨[dst],"threshold_digit",[.value (.local arg)],site,restF,pending,rfl,
      threshold_prepare (c := parentF) liveSource arg dst ba bd binding read destination typed⟩
  let variant : CallSetup q LaserFragment.fn_937 d baseV := by
    refine ⟨[dst],"threshold_digit",[.value (.local arg)],site,tail ++ i.variant.todo,pendingV,rfl,?_⟩
    rw [threshold_prepare_program lookup]
    exact threshold_prepare (c := parentV) liveTarget arg dst baV bdV bindingV
      ((paired.reads arg).symm.trans read) destinationV typedV
  have readyF : FrameReady LaserFragment.fn_937 baseF := threshold_ready liveSource
  have readyV : FrameReady LaserFragment.fn_937 baseV := threshold_ready liveTarget
  have pre : LiteWire.ThresholdPre i.af baseF :=
    ⟨index,⟨rfl,readyF⟩,threshold_pool pool,threshold_inputs parentF dst index⟩
  have formals : ∀ name ∈ LaserFragment.fn_937.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    intro name member
    have named : name = "i@265" := by simpa [LaserFragment.fn_937,paramNames] using member
    subst name
    exact (threshold_inputs parentF dst index ("i@265",.bits .w64 index) (by simp)).trans
      (threshold_inputs parentV dst index ("i@265",.bits .w64 index) (by simp)).symm
  let map := suspended_cell_map_of_sync i paired
  let entries := scalar_entry_of_sync interface i paired frozen variant (by rfl) lookup (by rfl)
    readyF readyV rfl formals (by intro spec member; change Param.buffer spec ∈ [Param.value "i@265"] at member; simp at member) map
  let setup := preparedPair_of_entries interface i paired frozen variant pre entries footprint
  refine ⟨setup,rfl,rfl,?_,tail,restEq,rfl⟩
  intro name b e source target
  exact map.named name b e source target

#print axioms threshold_argument_of_prepared
#print axioms threshold_prepared_pair_of_sync
end S4Shape.Callee
