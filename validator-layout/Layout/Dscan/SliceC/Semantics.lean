import Layout.Dscan.SliceC.Coordinates

/-! [inferred] Flow instructions change only the PC. The shared relation
therefore survives a checked flow path without a memory-policy adaptation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — every target administrative instruction retains the complete prefix safety contract.
-/
namespace Layout.Dscan.SliceC
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option maxRecDepth 1000000

theorem flow_machine (i : Instr) (flow : stepClass i = .flow) (s : Arm64.State) :
    Arm64.exec i s = {s with pc := (Arm64.exec i s).pc} := by
  cases i <;> simp only [stepClass] at flow <;> try contradiction
  case branch link off => cases link <;> simp_all [Arm64.exec]
  all_goals rfl

theorem flow_ghost (i : Instr) (flow : stepClass i = .flow) (s : MState) :
    Word.exec i s = {s with machine := {s.machine with pc := (Arm64.exec i s.machine).pc}} := by
  have stores : Conformance.stores i s.machine = [] := by
    cases i <;> simp_all [stepClass,Conformance.stores]
  simp only [Word.exec,written,stores,List.any_nil,Bool.or_false]
  rw [flow_machine i flow s.machine]

theorem flow_after (env : AddressUse.Env) (i : Instr) (flow : stepClass i = .flow) :
    siteAfter env i = env := by
  cases i <;> simp only [stepClass] at flow <;> try contradiction
  case branch link off => cases link <;> simp_all [siteAfter,site,afterRule]
  all_goals rfl

theorem flow_reserved (i : Instr) (flow : stepClass i = .flow) : ReservedInstruction i := by
  intro s
  rw [flow_machine i flow s]
  exact ⟨rfl,rfl,rfl,rfl,fun _ _ _ => rfl⟩

theorem flow_safe (i : Instr) (flow : stepClass i = .flow) (s : MState) :
    ∀ event ∈ Lower.accesses i s.machine, AccessAllowed s event := by
  have accesses : Lower.accesses i s.machine = [] := by
    cases i <;> simp_all [stepClass,Lower.accesses]
  intro event member
  rw [accesses] at member
  cases member

theorem single_segment {c : Candidate} (i : Instr) (flow : stepClass i = .flow)
    (t : MState) (decoded : decode (t.machine.mem.readLE t.machine.pc 4) = some i)
    (inCode : CodePC c.artifact.words c.artifact.codeBitmap t.entry.input.imageBase t.machine.pc) :
    Segment c [i] t :=
  ⟨⟨decoded,trivial⟩,⟨flow_safe i flow t,trivial⟩,⟨inCode,trivial⟩,
    by intro j member; have same : j = i := List.mem_singleton.mp member; subst j
       exact flow_reserved i flow⟩

theorem nil_segment (c : Candidate) (t : MState) : Segment c [] t :=
  ⟨trivial,trivial,trivial,by intro i h; cases h⟩

theorem append_segment {c : Candidate} {left right : List Instr} {t : MState}
    (a : Segment c left t) (b : Segment c right (Word.execute left t)) :
    Segment c (left++right) t :=
  ⟨(Word.decodes_append ..).mpr ⟨a.decoded,b.decoded⟩,
    (Word.safe_append ..).mpr ⟨a.safe,b.safe⟩,
    (Word.inCode_append ..).mpr ⟨a.inCode,b.inCode⟩,
    fun i member => (List.mem_append.mp member).elim (a.reserved i) (b.reserved i)⟩

theorem flow_last {c : Candidate} {b : Block} (facts : BlockFacts c b)
    (offset : Nat) (inside : offset < b.words) (i : Instr)
    (decoded : oldWords[b.oldStart+offset]?.bind decode = some i)
    (flow : stepClass i = .flow) : offset = b.words-1 := by
  by_cases last : offset = b.words-1
  · exact last
  have body : Layout.body c.map oldWords c.words b = true := by
    exact (Bool.and_eq_true_iff.mp facts.checked).1
  have localCheck := List.all_eq_true.mp body offset (List.mem_range.mpr (by omega))
  simp only [decoded] at localCheck
  cases i <;> simp_all [ordinary,stepClass]

theorem advance_path {c : Candidate} (checked : check c = true)
    {e : Entry c} {p : Pairing e} (run : OldExecution p) (typing : Typing run)
    (k : Nat) (s t s' : MState) (i : Instr) (before : k < run.fuel)
    (related : Related run typing k s t)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i)
    (stepped : FragmentV1Machine.step s = some s') (flow : stepClass i = .flow)
    (code : List Instr) (short : code.length ≤ 2) (path : Segment c code t)
    (newPC : Addr)
    (executed : Word.execute code t = {t with machine := {t.machine with pc := newPC}})
    (pc : CodeRel c.map p.a.imageBase e.a.imageBase (Arm64.exec i s.machine).pc newPC) :
    Advance run typing k s' t := by
  have oldStep : Word.exec i s = s' := Option.some.inj ((Word.step_eq s i decoded).symm.trans stepped)
  have reached : FragmentV1Machine.run (k+1) p.initial = some s' :=
    Word.run_trans related.reached (by simp [FragmentV1Machine.run,stepped])
  have oldEq : s' = {s with machine := {s.machine with pc := (Arm64.exec i s.machine).pc}} :=
    oldStep.symm.trans (flow_ghost i flow s)
  have interior : k+1 < run.fuel := by
    by_cases nextBefore : k+1 < run.fuel
    · exact nextBefore
    exfalso
    have endEq : k+1 = run.fuel := by omega
    have raw : Arm64.run (k+1) p.initial.machine = some s'.machine := by
      rw [← FragmentV1Machine.run_projection,reached]
      rfl
    have outside := ((run.external (k+1) (by omega) s'.machine raw).2 endEq).2.2
    have input : p.initial.entry.input = p.a := by rw [p.artifact.canonical]; rfl
    rw [input,oldEq] at outside
    exact outside (code_rel_inside checked p _ _ pc)
  have env := (typing.step k before s i related.reached decoded).2
  rw [flow_after _ i flow] at env
  refine ⟨code,short,path,?_⟩
  rw [executed,oldEq]
  refine ⟨by omega,?_,related.oldEntry,related.newEntry,?_,related.ghosts,
    related.poolGhosts,related.oldPlaced,related.newPlaced,fun _ => pc,?_⟩
  · simpa only [oldEq] using reached
  · rw [env]
    exact related.state.pc _ _
  · intro ended
    omega

end Layout.Dscan.SliceC
