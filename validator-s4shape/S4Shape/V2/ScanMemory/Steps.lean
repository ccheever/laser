import S4Shape.V2.ScanMemory.Trace
import Validator.Lower.FragmentV1.Simulation.Frames.Setup
import Validator.Lower.FragmentV1.Simulation.Statements.MemorySource

-- @ref LLP 0002.003#118-s4-the-route — extract byte traces from real checked IR steps, including calls and returns.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

private theorem perform_ok {p : Program} {c t : Config}
    (h : step p c = .next t) : perform p c = .ok (.next t) := by
  unfold step at h
  cases hp : perform p c <;> simp_all

private theorem silent {s t : State}
    (memory : t.mem = s.mem) (initialized : t.initialized = s.initialized)
    (accesses : t.accesses = s.accesses) : ∃ ws, Trace s t ws :=
  ⟨[], .reads memory initialized [] (by simpa using accesses) (by simp)⟩

private theorem read {s t : State} (b : Buffer) (fld : Field) (addr : Addr) (site : Site)
    (memory : t.mem = s.mem) (initialized : t.initialized = s.initialized)
    (accesses : t.accesses = s.accesses) :
    ∃ ws, Trace s (recordAccess t b fld addr false site) ws := by
  refine ⟨[], .reads memory initialized [⟨b.region,b.role,false,addr,fld.ty.bytes,site⟩]
    ?_ (by simp)⟩
  simp only [recordAccess, accesses, List.singleton_append]

private theorem stored {p : Program} {a : EntryInput} {s : State}
    (b : Buffer) (fld : Field) (addr : Addr) (value : Value) (site : Site)
    (typed : fld.ty.accepts value = true)
    (allowed : AccessAllowed p a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩) :
    ∃ ws, Trace s (storedState s b fld addr value site) ws := by
  obtain ⟨region, _, _, _, nowrap, _, upper, _⟩ := allowed
  have bound : addr.toNat + fld.ty.bytes ≤ 2^64 := by
    unfold Region.NoWrap at nowrap
    dsimp only at upper
    omega
  exact ⟨[⟨addr,fld.ty,value⟩], .store ⟨addr,fld.ty,value⟩ typed bound
    ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ rfl rfl rfl rfl rfl rfl⟩

/-- Every checked transition has an exact byte/access projection. No property
of the chosen source program, its locals or its callers is assumed. -/
theorem step_trace (p : Program) (a : EntryInput) (c t : Config)
    (next : step p c = .next t) (safe : SafeTransition p a c.state t.state) :
    ∃ ws, Trace c.state t.state ws := by
  by_cases transfer : FrameTransfer c
  · have source := Frames.sourceTransfer p c t transfer next
    cases source with
    | call dst name args site rest todo prepared =>
      have effect := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      exact silent effect.1 effect.2.1 effect.2.2.1
    | returned es vs rest todo evaluated returned =>
      have effect := Frames.returnValues_preserves {c with todo := rest} t vs returned
      exact silent effect.1 effect.2.1 effect.2.2.1
    | implicit todo void returned =>
      have effect := Frames.returnValues_preserves c t [] returned
      exact silent effect.1 effect.2.1 effect.2.2.1
  · have hp := perform_ok next
    cases c with
    | mk state frame todo callers =>
      cases todo with
      | nil => exact False.elim (transfer trivial)
      | cons task rest =>
        cases task with
        | stmt statement =>
          cases statement with
          | assign dst expr =>
            obtain ⟨v,s,_,write,rfl⟩ := Statements.assign_source p ⟨state,frame,[],callers⟩ t rest dst expr next
            have effect := Frames.write_preserves frame state s dst v write
            exact silent effect.1 effect.2.1 effect.2.2.1
          | load dst buf idx field check =>
            obtain ⟨b,fld,addr,s,_,write,rfl⟩ := Statements.load_source p ⟨state,frame,[],callers⟩ t rest dst buf idx field check next
            have effect := Frames.write_preserves frame state s dst _ write
            exact read b fld addr check.site effect.1 effect.2.1 effect.2.2.1
          | store buf idx field expr check =>
            obtain ⟨b,fld,addr,v,_,_,typed,rfl,allowed⟩ :=
              Statements.store_allowed p a ⟨state,frame,[],callers⟩ t rest buf idx field expr check next safe
            exact stored b fld addr v check.site typed allowed
          | call dst name args site | ret es =>
            all_goals exact False.elim (transfer trivial)
          | loadLane dst buf offset check =>
            simp only [perform,performStmt] at hp
            obtain ⟨tuple,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
            rcases tuple with ⟨b,addr,ok⟩
            cases ok with
            | false => cases hp
            | true =>
              simp only [Bool.not_true, Bool.false_eq_true, ite_false] at hp
              obtain ⟨s,write,hp⟩ := (Statements.bind_ok _ _ _).mp hp
              have eq := (Transition.next.inj (Except.ok.inj hp)).symm
              subst t
              have effect := Frames.write_preserves frame state s dst _ write
              exact read b ⟨"$lane",0,.lane128⟩ addr check.site effect.1 effect.2.1 effect.2.2.1
          | storeLane buf offset expr check =>
            simp only [perform,performStmt] at hp
            obtain ⟨tuple,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
            rcases tuple with ⟨b,addr,ok⟩
            cases ok with
            | false => cases hp
            | true =>
              simp only [Bool.not_true, Bool.false_eq_true, ite_false] at hp
              obtain ⟨v,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
              cases typed : Ty.lane128.accepts v with
              | false => simp [typed] at hp
              | true =>
                simp only [typed, Bool.not_true, Bool.false_eq_true, ite_false] at hp
                have eq := (Transition.next.inj (Except.ok.inj hp)).symm
                subst t
                apply stored b ⟨"$lane",0,.lane128⟩ addr v check.site typed
                exact Statements.safe_logged_access rfl safe
          | skip | seq _ _ | guard _ _ _ | fact _ | invariant _
          | checkAccess _ _ _ _ _ | ite _ _ _ _ | «while» _ _ _ _
          | breakLoop | continueLoop =>
            all_goals simp only [perform, performStmt, bind, Except.bind, pure, Except.pure] at hp
            all_goals repeat' (first | split at hp | simp only [bind, Except.bind,
              pure, Except.pure, Bool.not_true, Bool.not_false, Bool.false_eq_true,
              Bool.true_eq, ite_false, ite_true] at hp)
            all_goals try contradiction
            all_goals cases hp <;> exact ⟨[], Trace.refl _⟩
        | branch _ _ _ | loopHead _ _ _ _ _ | loopTest _ _ _ _ _
        | loopBreak _ | loopNext _ _ _ _ _ =>
          all_goals simp only [perform, bind, Except.bind, pure, Except.pure] at hp
          all_goals repeat' (first | split at hp | simp only [bind, Except.bind,
            pure, Except.pure, Bool.not_true, Bool.not_false, Bool.false_eq_true,
            Bool.true_eq, ite_false, ite_true] at hp)
          all_goals try contradiction
          all_goals cases hp <;> exact ⟨[], Trace.refl _⟩

theorem steps_trace (path : Steps p n c t) (safe : AccessSafe p a n c) :
    ∃ ws, Trace c.state t.state ws := by
  induction path with
  | refl c => exact ⟨[], Trace.refl _⟩
  | @cons c middle n t next path ih =>
    simp only [AccessSafe, next] at safe
    obtain ⟨first,trace⟩ := step_trace p a c middle next safe.1
    obtain ⟨second,rest⟩ := ih safe.2
    exact ⟨first ++ second, trace.trans rest⟩

theorem segment_trace (segment : Segment p stmt c exit_ vs t n)
    (safe : AccessSafe p a n {c with todo := .stmt stmt :: c.todo}) :
    ∃ ws, Trace c.state t.state ws :=
  steps_trace (c := {c with todo := .stmt stmt :: c.todo}) segment.path safe

theorem step_nextCell (next : step p c = .next t) : c.state.nextCell ≤ t.state.nextCell := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,fn,_,counter,_⟩ :=
        Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      rw [counter]
      exact Nat.le_add_right _ _
    | returned es vs rest todo evaluated returned =>
      exact Nat.le_of_eq (Frames.returnValues_preserves {c with todo := rest} t vs returned).2.2.2.symm
    | implicit todo void returned =>
      exact Nat.le_of_eq (Frames.returnValues_preserves c t [] returned).2.2.2.symm
  · exact Nat.le_of_eq (Statements.preserves_frame transfer next).2.2.symm

theorem steps_nextCell (path : Steps p n c t) : c.state.nextCell ≤ t.state.nextCell := by
  induction path with
  | refl _ => exact Nat.le_refl _
  | cons next _ ih => exact Nat.le_trans (step_nextCell next) ih

theorem segment_nextCell (segment : Segment p stmt c exit_ vs t n) :
    c.state.nextCell ≤ t.state.nextCell :=
  steps_nextCell (c := {c with todo := .stmt stmt :: c.todo}) segment.path

#print axioms step_trace
#print axioms segment_trace
#print axioms segment_nextCell
end S4Shape.V2.ScanMemory
