import S6.SurfaceReplay

/-!
[inferred] Continuation-passing prefixes over actual scopes. Unlike the old
template convenience API, these retain arbitrary loans and readonly metadata
and support every mutable root in scan_line.
-- @ref LLP 0002.003.001#8-the-s6-pilot — construct composition without branch histories.
-/
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 S6.Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def Prefix (layouts : List Layout) (p : Surface.Program) (ss : List Surface.Stmt)
    (s : Scope) (flow : Surface.Flow) (t : Scope) : Prop :=
  ∀ suffix out final, ResumePath layouts p suffix flow t out final →
    BodyPath layouts p (ss ++ suffix) s out final

namespace Prefix

theorem nil : Prefix layouts p [] s .normal s := by
  intro suffix out final rest
  exact rest

theorem append (first : Prefix layouts p pre s .normal middle)
    (last : Prefix layouts p suffix middle flow final) :
    Prefix layouts p (pre ++ suffix) s flow final := by
  intro tail out done rest
  simpa only [List.append_eq,List.append_assoc] using first (suffix ++ tail) out done (last tail out done rest)

theorem append_exit (first : Prefix layouts p pre s flow final) (exit_ : flow ≠ .normal) :
    Prefix layouts p (pre ++ suffix) s flow final := by
  intro tail out done rest
  have resume : ResumePath layouts p (suffix ++ tail) flow final out done := by
    cases flow <;> first | exact False.elim (exit_ rfl) | exact rest
  simpa only [List.append_eq,List.append_assoc] using first (suffix ++ tail) out done resume

theorem to_path (prefix_ : Prefix layouts p ss s flow t) : BodyPath layouts p ss s flow t := by
  have close : ResumePath layouts p [] flow t flow t := by
    cases flow <;> first | exact BodyPath.nil | exact ⟨rfl,rfl⟩
  simpa using prefix_ [] flow t close

theorem letMut (value : ExprPath layouts p e s v t)
    (rest : Prefix layouts p ss
      {t with context := t.context.set n v,readonly := t.readonly.filter (· != n)} flow final) :
    Prefix layouts p (.letMut n e :: ss) s flow final := by
  intro suffix out done tail
  exact BodyPath.letMut value (rest suffix out done tail)

theorem binding (value : ExprPath layouts p e s v t)
    (rest : Prefix layouts p ss
      {t with context := t.context.set n v,readonly := if mutable_ then t.readonly.filter (· != n) else n :: t.readonly.filter (· != n)} flow final) :
    Prefix layouts p (.binding mutable_ n ty e :: ss) s flow final := by
  intro suffix out done tail
  exact BodyPath.binding value (rest suffix out done tail)

theorem branch (test : ExprPath layouts p e s (.bool b) t)
    (body : Prefix layouts p ((if b then yes else no) ++ ss) t flow final) :
    Prefix layouts p (.branch e yes no :: ss) s flow final := by
  intro suffix out done tail
  apply BodyPath.branch test
  simpa only [List.append_eq,List.append_assoc] using body suffix out done tail

theorem elseIf (test : ExprPath layouts p e s (.bool b) t)
    (body : Prefix layouts p ((if b then yes else [next]) ++ ss) t flow final) :
    Prefix layouts p (.elseIf e yes next :: ss) s flow final := by
  intro suffix out done tail
  apply BodyPath.elseIf test
  simpa only [List.append_eq,List.append_assoc] using body suffix out done tail

theorem earlyReturn (value : ExprPath layouts p e s v t) :
    Prefix layouts p (.earlyReturn e :: ss) s (.returned v) t := by
  intro suffix out done tail
  obtain ⟨rfl,rfl⟩ := tail
  exact BodyPath.earlyReturn value

theorem breakLoop : Prefix layouts p (.breakLoop :: ss) s .breakLoop s := by
  intro suffix out done tail
  obtain ⟨rfl,rfl⟩ := tail
  exact BodyPath.breakLoop

theorem continueLoop : Prefix layouts p (.continueLoop :: ss) s .continueLoop s := by
  intro suffix out done tail
  obtain ⟨rfl,rfl⟩ := tail
  exact BodyPath.continueLoop

theorem setLocal (allowed : (s.readonly.contains n || s.loans.contains n) = false)
    (value : ExprPath layouts p e s v t)
    (rest : Prefix layouts p ss {t with context := t.context.set n v} flow final) :
    Prefix layouts p (.set (.local n) e :: ss) s flow final := by
  intro suffix out done tail
  exact BodyPath.setLocal allowed value (rest suffix out done tail)

theorem addLocal (allowed : (s.readonly.contains n || s.loans.contains n) = false)
    (read : s.context.read n = .ok x) (rhs : ExprPath layouts p e s y t)
    (sum : checkedBinary .add x y = .ok v)
    (rest : Prefix layouts p ss {t with context := t.context.set n v} flow final) :
    Prefix layouts p (.addAssign (.local n) e :: ss) s flow final := by
  intro suffix out done tail
  exact BodyPath.addLocal allowed read rhs sum (rest suffix out done tail)

theorem invoke (call : ExprPath layouts p (.call name args) s .unit t)
    (rest : Prefix layouts p ss t flow final) :
    Prefix layouts p (.invoke name args :: ss) s flow final := by
  intro suffix out done tail
  exact BodyPath.invoke call (rest suffix out done tail)

end Prefix
end S6.ScanLine
