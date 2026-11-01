import Layout.Dscan.Slices

/-! [inferred] Local data-rule replay, including the live indexed-memory rules.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain full vector and initialized-link relations.
-/
namespace Layout.Dscan.SliceD
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

theorem data_pc (i : Instr) (kind : stepClass i = .data) (s : Arm64.State) :
    (Arm64.exec i s).pc = s.pc+4 := by
  cases i <;> simp_all [stepClass, Arm64.exec]
  rename_i link off
  cases link <;> simp_all

theorem normal_guards {c : Candidate} {e : Entry c} (p : Pairing e)
    (env : AddressUse.Env) (i : Instr) (rule : Rule) (s t : MState)
    (kind : stepClass i = .data) (atSite : site env i = .normal rule)
    (checked : checkRule (SPromote.Context.links.map (BitVec.ofNat 64)).toArray env i i rule = true)
    (access : AccessAt p env i s) :
    Guards p.policy p.resume i i rule s.machine t.machine ∧
      RestoreReady s.initialized i rule s.machine := by
  unfold AccessAt at access
  rw [atSite] at access
  cases rule
  case call =>
    cases i <;> simp [checkRule] at checked
    rename_i link off
    subst link
    contradiction
  case poolAdr =>
    cases i <;> simp_all only [stepClass, Guards, RestoreReady, reduceCtorEq, and_true]
  case literal =>
    cases i <;> simp_all only [stepClass, Guards, RestoreReady, reduceCtorEq, and_true]
  all_goals
    cases i <;> simp_all only [Guards, RestoreReady, and_true]
  all_goals
    rename_i load size rt rn mode
    cases mode <;> simp_all only [and_true, implies_true]

def afterIndexedInitialized (initialized : Addr → Bool) (i : Instr) (rule : IndexedRule)
    (s : Arm64.State) : Addr → Bool :=
  match rule, i with
  | .store, .memory _ size _ rn (.reg rm ext amount) =>
    mark initialized (s.readX rn true+(extend ext (s.readX rm) <<< amount)) size.bytes
  | _, _ => initialized

theorem indexed_initialization (env : AddressUse.Env) (i : Instr) (rule : IndexedRule)
    (checked : checkIndexed env i i rule = true) (s : MState) :
    (Word.exec i s).initialized = afterIndexedInitialized s.initialized i rule s.machine := by
  simp only [checkIndexed, Bool.and_eq_true, decide_eq_true_eq] at checked
  obtain ⟨_,checked⟩ := checked
  split at checked <;> simp only [Bool.false_eq_true, Bool.and_eq_true] at checked
  rename_i load size rt rn rm ext amount
  obtain ⟨index,checked⟩ := checked
  cases rule <;> simp only [Bool.and_eq_true, Bool.not_eq_true', decide_eq_true_eq] at checked
  · obtain ⟨rfl,_⟩ := checked
    simp [Word.exec,FragmentV1Machine.written,Conformance.stores,afterIndexedInitialized]
  · obtain ⟨⟨rfl,_⟩,_⟩ := checked
    funext addr
    simp [Word.exec,FragmentV1Machine.written,Conformance.stores,mark,Arm64.address,afterIndexedInitialized]
  · obtain ⟨⟨rfl,_⟩,_⟩ := checked
    simp [Word.exec,FragmentV1Machine.written,Conformance.stores,afterIndexedInitialized]

theorem indexed_live_sound (env : AddressUse.Env) (i : Instr) (rule : IndexedRule)
    (checked : checkIndexed env i i rule = true)
    (p : MemoryPolicy) (resume : Addr → Addr → Prop) (s t : MState)
    (related : AddressUse.Related resume p.oldPool p.newPool
      (p.LiveRel resume s.initialized) env s.machine t.machine)
    (guards : indexedGuards p i rule s.machine) :
    AddressUse.Related resume p.oldPool p.newPool
      (p.LiveRel resume (Word.exec i s).initialized) (afterIndexed env i rule)
      (Word.exec i s).machine (Word.exec i t).machine := by
  have projected : AddressUse.Related resume (p.livePolicy s.initialized).oldPool
      (p.livePolicy s.initialized).newPool ((p.livePolicy s.initialized).Rel resume)
      env s.machine t.machine :=
    related.mapMemory ((p.livePolicy_rel resume s.initialized _ _).mpr)
  have liveGuards : indexedGuards (p.livePolicy s.initialized) i rule s.machine := by
    cases i <;> simp only [indexedGuards] at guards ⊢ <;> try contradiction
    rename_i load size rt rn mode
    cases mode <;> simp only at guards ⊢ <;> try contradiction
    cases rule
    · exact guards
    · exact p.livePolicy_storeOutside s.initialized _ _ guards
    · exact guards
  have after := (indexed_rule_sound env i i rule checked (p.livePolicy s.initialized)
    resume s.machine t.machine projected liveGuards).mapMemory
    ((p.livePolicy_rel resume s.initialized _ _).mp)
  rw [indexed_initialization env i rule checked]
  cases rule
  · exact after
  · cases i <;> simp only [indexedGuards] at guards <;> try contradiction
    rename_i load size rt rn mode
    cases mode <;> simp only at guards <;> try contradiction
    exact after.mapMemory (p.live_mark_outside resume s.initialized _ _ guards _ _)
  · exact after

theorem data_state {c : Candidate} {e : Entry c} (p : Pairing e)
    (env : AddressUse.Env) (i : Instr) (s t : MState)
    (kind : stepClass i = .data) (checked : siteCheck env i = true)
    (access : AccessAt p env i s)
    (related : AddressUse.Related p.resume p.policy.oldPool p.policy.newPool
      (p.policy.LiveRel p.resume s.initialized) env s.machine t.machine) :
    AddressUse.Related p.resume p.policy.oldPool p.policy.newPool
      (p.policy.LiveRel p.resume (Word.exec i s).initialized) (siteAfter env i)
      (Word.exec i s).machine (Word.exec i t).machine := by
  cases atSite : site env i with
  | normal rule =>
    have accepted : checkRule (SPromote.Context.links.map (BitVec.ofNat 64)).toArray
        env i i rule = true := by simpa only [siteCheck, atSite] using checked
    obtain ⟨guards, ready⟩ := normal_guards p env i rule s t kind atSite accepted access
    have after := live_rule_sound _ env i i rule accepted p.policy p.resume
      s.initialized s.machine t.machine related guards ready
    simpa only [siteAfter, atSite, Word.exec, ← checked_initialization _ env i i rule accepted]
      using after
  | indexed rule =>
    simpa only [siteAfter,atSite] using
      indexed_live_sound env i rule (by simpa only [siteCheck,atSite] using checked)
        p.policy p.resume s t related (by simpa only [AccessAt,atSite] using access)

#print axioms data_state
end Layout.Dscan.SliceD
