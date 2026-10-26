import S4Shape.V2.Prep.AtEntry
import S4Shape.Callee.HelperRows
import Validator.Showcase.LexerCore.PunctCall

/-!
[inferred] Punctuation has no borrowed buffers or cells. Reuse the proved
S3 preparation on each actual frame, with q's exact function lookup.
-- @ref LLP 0002.003#118-s4-the-route — construct paired punctuation entries from initialized byte arguments.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

theorem punct_prepare_program (lookup : q.function "punct" = .ok LaserFragment.fn_951) :
    prepareCall q c dst "punct" args = prepareCall lexerS3 c dst "punct" args := by
  simp only [prepareCall,lookup,punct_lookup]

def CallSetup.of_prepared {caller callee : Config} {p : Program} {fn : Function}
    {destinations : List Name} {name : Name} {args : List CallArg} {site : Site} {rest : List Task}
    (pending : caller.todo = .stmt (.call destinations name args site) :: rest)
    (prepared : prepareCall p {caller with todo := rest} destinations name args = .ok callee)
    (lookup : p.function name = .ok fn) : CallSetup p fn caller {callee with todo := []} := by
  have todo : callee.todo = [.stmt fn.body] := by
    have result := Frames.prepareCall_preserves p {caller with todo := rest} callee destinations name args prepared
    obtain ⟨actual,actualLookup,counter,function,results,todo,callers⟩ := result.2.2.2
    have same : actual = fn := Except.ok.inj (actualLookup.symm.trans lookup)
    subst actual
    exact todo
  refine ⟨destinations,name,args,site,rest,pending,rfl,?_⟩
  have eta : {callee with todo := [.stmt fn.body]} = callee := by
    cases callee
    simp_all
  simpa only [eta] using prepared

theorem punct_prepared_pair_of_sync {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "punct" = .ok LaserFragment.fn_951)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (rank : 0 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (arg0 arg1 dst : Name) (left right : BitVec 8) (bd : Binding)
    (read0 : c.frame.read c.state arg0 = .ok (.bits .w8 left))
    (read1 : c.frame.read c.state arg1 = .ok (.bits .w8 right))
    (destination : c.frame.binding dst = .ok bd) (typed : bd.decl.ty = .int .w32 .unsigned .machine)
    (pending : c.todo = .stmt (.call [dst] "punct" [.value (.local arg0),.value (.local arg1)] site) :: restF) :
    ∃ setup : PreparedPair q LaserFragment.fn_951 LaserFragment.fn_951 PunctPre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo := by
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  obtain ⟨bdV,destinationV⟩ := sync_binding_exists i paired destination
  have decl : bd.decl = bdV.decl := by
    have shape := liveF.shape.trans liveV.shape.symm
    simpa only [destination,destinationV,Except.map,Except.ok.injEq] using binding_declarations_equal shape dst
  have typedV : bdV.decl.ty = .int .w32 .unsigned .machine := by rw [← decl]; exact typed
  have rankF : 0 < callRank c.frame.function := by rw [liveF.function]; exact rank
  have rankV : 0 < callRank d.frame.function := by rw [liveV.function]; exact rank
  let parentF := {c with todo := restF}
  let parentV := {d with todo := tail ++ i.variant.todo}
  obtain ⟨calleeF,preparedF,readyF,inputsF,_⟩ := punct_preparation parentF dst arg0 arg1 left right destination typed read0 read1
    (fun b member => (liveF.bounds b member).1) liveF.fresh rankF
    (fun saved member => Nat.lt_trans rank (liveF.callers saved member))
  obtain ⟨calleeV,preparedV,readyV,inputsV,_⟩ := punct_preparation parentV dst arg0 arg1 left right destinationV typedV
    ((paired.reads arg0).symm.trans read0) ((paired.reads arg1).symm.trans read1)
    (fun b member => (liveV.bounds b member).1) liveV.fresh rankV
    (fun saved member => Nat.lt_trans rank (liveV.callers saved member))
  let frozen := CallSetup.of_prepared pending preparedF (by rfl)
  have preparedQ : prepareCall q parentV [dst] "punct" [.value (.local arg0),.value (.local arg1)] = .ok calleeV := by
    rw [punct_prepare_program lookup]; exact preparedV
  let variant := CallSetup.of_prepared pendingV preparedQ lookup
  have pre : PunctPre i.af {calleeF with todo := []} := ⟨left,right,⟨rfl,readyF⟩,inputsF⟩
  have formals : ∀ name ∈ LaserFragment.fn_951.params.flatMap paramNames,
      calleeF.frame.read calleeF.state name = calleeV.frame.read calleeV.state name := by
    intro name member
    change name ∈ ["c@5734","next@5741"] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact (inputsF ("c@5734",.bits .w8 left) (by simp)).trans (inputsV ("c@5734",.bits .w8 left) (by simp)).symm
    · have same := List.mem_singleton.mp member
      subst name
      exact (inputsF ("next@5741",.bits .w8 right) (by simp)).trans (inputsV ("next@5741",.bits .w8 right) (by simp)).symm
  let map := suspended_cell_map_of_sync i paired
  let entries := scalar_entry_of_sync interface i paired frozen variant (by rfl) lookup (by rfl)
    readyF readyV rfl formals (by intro spec member; change Param.buffer spec ∈ [Param.value "c@5734",Param.value "next@5741"] at member; simp at member) map
  let setup := preparedPair_of_entries interface i paired frozen variant pre entries footprint
  refine ⟨setup,rfl,rfl,?_,tail,restEq,rfl⟩
  intro name b e source target
  exact map.named name b e source target

#print axioms punct_prepared_pair_of_sync
end S4Shape.Callee
