import S4Shape.V2.ScanJoint.SlashCode
import S4Shape.V2.ScanJoint.AllocRead
import S4Shape.V2.ScanJoint.Identifier

-- @ref LLP 0002.003#118-s4-the-route — close the noncomment slash entry with actual checked lookahead, no prepared-call premise.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScanProgress (Sync BodyPoint LoadedPoint Path)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem checkpoint_source (sync : Sync o f v current cursor) (i : Nat) (bound : i < o.af.n+64) :
    f.state.mem (o.af.source+BitVec.ofNat 64 i) = o.frozen.state.mem (o.af.source+BitVec.ofNat 64 i) :=
  CoreRules.immutable_offset sync.frozenImmutable (Scan.sourceRegion_member o.af) rfl
    (Scan.source_nowrap o.ready.1) bound

theorem slash_front_pair (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (slash : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47)
    (noncomment : ¬(byteAt o.af b.frozen.state.mem b.cursor = 47 ∧
      byteAt o.af b.frozen.state.mem (b.cursor+1) = 47)) :
    ∃ f v, PairedPath o r.frozen r.variant f v ∧ Sync o f v b.current b.cursor ∧
      Inputs f (frontReads false 47 b.cursor b.current.base) ∧
      Inputs v (frontReads true 47 b.cursor b.current.base) ∧
      f.todo = .stmt Scan.bodyLeftTail :: .stmt Scan.bodyRightTail ::
        ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o) ∧
      v.todo = .stmt ScanProgress.leftTail :: .stmt ScanProgress.rightTail ::
        ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o) := by
  have inputF : Inputs r.frozen (frontInput 47 b.cursor b.current.base) := by
    intro nv member
    simp only [frontInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · simpa only [slash] using r.frozenByte ("c@1484",.bits .w8 (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))) (by simp)
    · exact frozen_state_inputs r.sync _ (by simp)
    · exact frozen_state_inputs r.sync _ (by simp [LexState.values])
  have inputV : Inputs r.variant (frontInput 47 b.cursor b.current.base) := by
    intro nv member
    simp only [frontInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · simpa only [slash] using r.variantByte ("c@1484",.bits .w8 (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))) (by simp)
    · exact variant_state_inputs r.sync _ (by simp)
    · exact variant_state_inputs r.sync _ (by simp [LexState.values])
  have bound : b.cursor+1 < o.af.n+64 := by have := b.inside; have := b.sync.finish_bound; omega
  have hn : o.af.n ≤ 16777214 := b.sync.frozenInv.1.1.1.1
  have lookF : r.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) ≠ 47 := by
    intro eq
    apply noncomment
    refine ⟨by change (b.frozen.state.mem _).toNat = 47; rw [slash]; rfl,?_⟩
    have same := (checkpoint_source r.sync (b.cursor+1) bound).trans
      (checkpoint_source b.sync (b.cursor+1) bound).symm
    change (b.frozen.state.mem _).toNat = 47
    rw [← same,eq]
    rfl
  have lookV : r.variant.state.mem (o.av.source+BitVec.ofNat 64 (b.cursor+1)) ≠ 47 := by
    rw [← (r.sync.source_bytes (b.cursor+1) bound).1]
    exact lookF
  obtain ⟨outF,execF,readsF⟩ := slash_front_frozen o.af r.frozen.state.mem b.cursor b.current.base bound hn lookF
  obtain ⟨outV,execV,readsV⟩ := slash_front_variant o.av r.variant.state.mem b.cursor b.current.base
    (by simpa only [o.same.2.2.2.2.1] using bound) (by simpa only [o.same.2.2.2.2.1] using hn) lookV
  let restF := .stmt Scan.bodyLeftTail :: .stmt Scan.bodyRightTail ::
    ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)
  let restV := .stmt ScanProgress.leftTail :: .stmt ScanProgress.rightTail ::
    ScanProgress.marker o.finish b.cursor (ScanProgress.variantTail o)
  let baseF := {r.frozen with todo := restF}
  let baseV := {r.variant with todo := restV}
  have rankF : 0 < callRank baseF.frame.function := by rw [r.sync.frozenLive.function]; decide
  have rankV : 0 < callRank baseV.frame.function := by rw [r.sync.variantLive.function]; decide
  have ranksF : ∀ caller ∈ baseF.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have := r.sync.frozenLive.callers caller member
    change 3 < callRank caller.frame.function at this
    omega
  have ranksV : ∀ caller ∈ baseV.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have := r.sync.variantLive.callers caller member
    change 3 < callRank caller.frame.function at this
    omega
  obtain ⟨f,checkedF,frameF,readF,agreeF,_⟩ := at_read_exec_sound baseF r.sync.frozenLive.shape
    r.sync.frozenLive.distinct r.sync.frozenInv.1 (Simple.agrees_of_inputs inputF)
    (fun binding member => (r.sync.frozenLive.bounds binding member).1) r.sync.frozenLive.fresh rankF ranksF execF
  have sourceV : IdentProof.VSource o.av baseV :=
    ⟨r.sync.contract,r.sync.variant_source,r.sync.source_initialized⟩
  have namesV : distinct (baseV.frame.buffers.map (·.name)) = true := by
    change distinct (r.variant.frame.buffers.map (·.name)) = true
    rw [r.sync.variantFrame]
    exact o.entries.variantBufferDistinct
  obtain ⟨v,checkedV,frameV,readV,agreeV,_⟩ := IdentProof.range_read_exec_sound baseV r.sync.variantLive.shape
    r.sync.variantLive.distinct sourceV namesV
    (byteFetch "b" o.av.source (o.av.n+64) r.variant.state.mem) (IdentProof.v_source_fetch sourceV)
    (Simple.agrees_of_inputs inputV) (fun binding member => (r.sync.variantLive.bounds binding member).1)
    r.sync.variantLive.fresh rankV ranksV execV
  have callersF : f.callers = r.frozen.callers := by cases checkedF.segment <;> assumption
  have callersV : v.callers = r.variant.callers := by cases checkedV.segment <;> assumption
  have effectF := ScanValues.Lockstep.effect_of_alloc_read r.sync.frozenLive frameF callersF
    (alloc_read_restrict readF (fun name member => List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))))
  have effectV := ScanValues.Lockstep.effect_of_alloc_read r.sync.variantLive frameV callersV
    (alloc_read_restrict readV (by
      intro name member
      rw [ScanProgress.params_eq] at member
      exact List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))))
  have pathF : Path lexerS3 o.af r.frozen f := by
    have steps := checkedF.segment.path
    have safe := checkedF.safe
    change Steps lexerS3 _ {r.frozen with todo := ScanProgress.frozenReadRest o b} f at steps
    change AccessSafe lexerS3 o.af _ {r.frozen with todo := ScanProgress.frozenReadRest o b} at safe
    rw [Split.restore_todo r.frozenTodo] at steps safe
    exact ⟨checkedF.count,steps,safe,checkedF.immutable,frameF,callersF⟩
  have pathV : Path shapeProgram o.av r.variant v := by
    have steps := checkedV.segment.path
    have safe := checkedV.safe
    change Steps shapeProgram _ {r.variant with todo := ScanProgress.variantReadRest o b} v at steps
    change AccessSafe shapeProgram o.av _ {r.variant with todo := ScanProgress.variantReadRest o b} at safe
    rw [Split.restore_todo r.variantTodo] at steps safe
    exact ⟨checkedV.count,steps,safe,checkedV.immutable,frameV,callersV⟩
  have paired := paired_read pathF pathV effectF effectV
  have afterInv := invariant_alloc_read r.sync.frozenInv frameF readF (fun _ h => List.mem_append_left _ h)
  have endRead : Inputs f [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (effectF.2.2.2.2.2.2.2.1 "end@1289" (by decide) (by simp)).trans
      (r.sync.endRead ("end@1289",u64 o.finish) (by simp))
  have cursorV : Inputs v [("i@1393",u64 b.cursor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    rw [frameV,readV.params "i@1393" (by simp [frontKeep,Scan.scanKeep])]
    exact r.sync.cursorRead ("i@1393",u64 b.cursor) (by simp)
  have after := sync_after_read r.sync paired effectF effectV (by simp)
    afterInv endRead cursorV (by simp)
  have todoF : f.todo = restF := by cases checkedF.segment <;> assumption
  have todoV : v.todo = restV := by cases checkedV.segment <;> assumption
  exact ⟨f,v,paired,after,inputs_of_agrees agreeF readsF,inputs_of_agrees agreeV readsV,todoF,todoV⟩

theorem slash_entry : SlashEntry := by
  intro o b r selected slash
  obtain ⟨f,v,path,sync,inputsF,inputsV,todoF,todoV⟩ := slash_front_pair o b r slash selected.2.1
  apply entry_of_front o b r f v path sync
  · simpa only [slash] using inputsF
  · simpa only [slash] using inputsV
  · exact todoF
  · exact todoV

#print axioms slash_front_pair
#print axioms slash_entry
end S4Shape.V2.ScanJoint.Identifier
