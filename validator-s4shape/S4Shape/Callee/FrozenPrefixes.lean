import S4Shape.Callee.MemorySafety

-- @ref LLP 0002.003#118-s4-the-route — derive ordinary access permission and write bounds from the actual frozen summary prefix.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem access_safe_suffix (path : Steps p count before c) (bound : count ≤ fuel)
    (safe : AccessSafe p a fuel before) : AccessSafe p a (fuel-count) c := by
  induction path generalizing fuel with
  | refl => simpa using safe
  | @cons before middle count c first tail ih =>
    cases fuel with
    | zero => omega
    | succ fuel =>
      simp only [AccessSafe,first] at safe
      simpa using ih (by omega) safe.2

theorem safe_path_log (path : Steps p count c t) (bound : count ≤ fuel)
    (safe : AccessSafe p a fuel c) : ∃ delta, t.state.accesses = delta ++ c.state.accesses := by
  induction path generalizing fuel with
  | refl => exact ⟨[],rfl⟩
  | @cons c middle count t first tail ih =>
    cases fuel with
    | zero => omega
    | succ fuel =>
      simp only [AccessSafe,first] at safe
      obtain ⟨tailDelta,tailLog⟩ := ih (by omega) safe.2
      rcases safe.1 with unchanged | ⟨event,logged,allowed⟩
      · exact ⟨tailDelta,tailLog.trans (congrArg (List.append tailDelta) unchanged)⟩
      · exact ⟨tailDelta ++ [event],by rw [tailLog,logged,List.append_assoc]; rfl⟩

theorem frozen_next_safe (run : FrozenRun fn a entry footprint mutable)
    (reached : Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c)
    (bound : count < run.count) (next : step lexerS3 c = .next t) :
    SafeTransition lexerS3 a c.state t.state := by
  have safe := access_safe_suffix reached (Nat.le_of_lt bound) run.safe
  have positive : 0 < run.count-count := by omega
  obtain ⟨remaining,equal⟩ := Nat.exists_eq_succ_of_ne_zero (Nat.ne_of_gt positive)
  rw [equal,AccessSafe,next] at safe
  exact safe.1

theorem frozen_logged_write_covered (run : FrozenRun fn a entry footprint mutable)
    (reached : Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c)
    (bound : count < run.count) (next : step lexerS3 c = .next t)
    (logged : t.state.accesses = event :: c.state.accesses) (write : event.write = true) :
    ∀ j, j < event.bytes → footprint (event.addr + BitVec.ofNat 64 j) := by
  let start := {entry with todo := .stmt fn.body :: entry.todo}
  have prefix_ : Steps lexerS3 (count+1) start t := reached.trans (.single next)
  have beforeLog := safe_path_log reached (Nat.le_of_lt bound) run.safe
  obtain ⟨beforeDelta,beforeLog⟩ := beforeLog
  have remaining := cancel_prefix prefix_ run.segment.path (by omega)
  have safeRemaining := access_safe_suffix prefix_ (by omega) run.safe
  obtain ⟨tailDelta,tailLog⟩ := safe_path_log remaining (Nat.le_refl _) safeRemaining
  obtain ⟨allDelta,allLog,bounded⟩ := run.effect.2.2.2.2.2.2.2.2
  have equal : allDelta = tailDelta ++ event :: beforeDelta := by
    apply List.append_cancel_right (bs := entry.state.accesses)
    rw [← allLog,tailLog,logged,beforeLog,List.append_assoc,List.cons_append]
  have member : event ∈ allDelta := by simp [equal]
  exact bounded event member write

theorem frozen_event_allowed (run : FrozenRun fn a entry footprint mutable)
    (reached : Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c)
    (bound : count < run.count) (next : step lexerS3 c = .next t)
    (logged : t.state.accesses = event :: c.state.accesses) :
    AccessAllowed lexerS3 a c.state event :=
  safe_event_of_cons (frozen_next_safe run reached bound next) logged

#print axioms frozen_next_safe
#print axioms frozen_logged_write_covered
#print axioms frozen_event_allowed
end S4Shape.Callee
