import S4Shape.V2.ScanMemory.Steps

-- @ref LLP 0002.003#118-s4-the-route — literal non-store transitions can stutter independently in the memory replay.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def storeHead (c : Config) : Bool :=
  match c.todo with
  | .stmt (.store _ _ _ _ _) :: _ | .stmt (.storeLane _ _ _ _) :: _ => true
  | _ => false

theorem silent_trace (memory : t.mem = s.mem) (initialized : t.initialized = s.initialized)
    (accesses : t.accesses = s.accesses) : Trace s t [] :=
  .reads memory initialized [] (by simpa using accesses) (by simp)

private theorem read_trace (b : Buffer) (fld : Field) (addr : Addr) (site : Site)
    (memory : t.mem = s.mem) (initialized : t.initialized = s.initialized)
    (accesses : t.accesses = s.accesses) : Trace s (recordAccess t b fld addr false site) [] := by
  refine .reads memory initialized [⟨b.region,b.role,false,addr,fld.ty.bytes,site⟩] ?_ (by simp)
  simp only [recordAccess,accesses,List.singleton_append]

private theorem perform_ok (h : step p c = .next t) : perform p c = .ok (.next t) := by
  unfold step at h
  cases hp : perform p c <;> simp_all

/-- This is checked by the actual literal statement's head. Calls and returns
themselves are silent; their memory-writing bodies must use a paired chunk. -/
theorem step_silent_trace (next : step p c = .next t) (head : storeHead c = false) :
    Trace c.state t.state [] := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest tasks prepared =>
      have effect := Frames.prepareCall_preserves p {c with todo := rest} t dst name args prepared
      exact silent_trace effect.1 effect.2.1 effect.2.2.1
    | returned es vs rest tasks evaluated returned =>
      have effect := Frames.returnValues_preserves {c with todo := rest} t vs returned
      exact silent_trace effect.1 effect.2.1 effect.2.2.1
    | implicit tasks void returned =>
      have effect := Frames.returnValues_preserves c t [] returned
      exact silent_trace effect.1 effect.2.1 effect.2.2.1
  · have hp := perform_ok next
    cases c with
    | mk state frame tasks callers =>
      cases tasks with
      | nil => exact False.elim (transfer trivial)
      | cons task rest =>
        cases task with
        | stmt statement =>
          cases statement with
          | store _ _ _ _ _ | storeLane _ _ _ _ => all_goals cases head
          | call _ _ _ _ | ret _ => all_goals exact False.elim (transfer trivial)
          | assign dst expr =>
            obtain ⟨v,s,_,write,rfl⟩ := Statements.assign_source p ⟨state,frame,[],callers⟩ t rest dst expr next
            have effect := Frames.write_preserves frame state s dst v write
            exact silent_trace effect.1 effect.2.1 effect.2.2.1
          | load dst buf idx field check =>
            obtain ⟨b,fld,addr,s,_,write,rfl⟩ := Statements.load_source p ⟨state,frame,[],callers⟩ t rest dst buf idx field check next
            have effect := Frames.write_preserves frame state s dst _ write
            exact read_trace b fld addr check.site effect.1 effect.2.1 effect.2.2.1
          | loadLane dst buf offset check =>
            simp only [perform,performStmt] at hp
            obtain ⟨tuple,_,hp⟩ := (Statements.bind_ok _ _ _).mp hp
            rcases tuple with ⟨b,addr,ok⟩
            cases ok <;> try cases hp
            simp only [Bool.not_true,Bool.false_eq_true,ite_false] at hp
            obtain ⟨s,write,hp⟩ := (Statements.bind_ok _ _ _).mp hp
            cases hp
            have effect := Frames.write_preserves frame state s dst _ write
            exact read_trace b ⟨"$lane",0,.lane128⟩ addr check.site effect.1 effect.2.1 effect.2.2.1
          | skip | seq _ _ | guard _ _ _ | fact _ | invariant _ | checkAccess _ _ _ _ _
          | ite _ _ _ _ | «while» _ _ _ _ | breakLoop | continueLoop =>
            all_goals simp only [perform,performStmt,bind,Except.bind,pure,Except.pure] at hp
            all_goals repeat' (first | split at hp | simp only [bind,Except.bind,pure,Except.pure,
              Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at hp)
            all_goals try contradiction
            all_goals cases hp <;> exact .refl _
        | branch _ _ _ | loopHead _ _ _ _ _ | loopTest _ _ _ _ _ | loopBreak _ | loopNext _ _ _ _ _ =>
          all_goals simp only [perform,bind,Except.bind,pure,Except.pure] at hp
          all_goals repeat' (first | split at hp | simp only [bind,Except.bind,pure,Except.pure,
            Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at hp)
          all_goals try contradiction
          all_goals cases hp <;> exact .refl _

#print axioms step_silent_trace
end S4Shape.V2.ScanMemory
