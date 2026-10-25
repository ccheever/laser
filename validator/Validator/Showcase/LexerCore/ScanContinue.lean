import Validator.Showcase.LexerCore.ScanLoop
import Validator.Showcase.LexerCore.Effects

/-!
[inferred] The whitespace edge through the entire outer body, including the
real nearest-loop continue transition. Remaining body branches stay separate.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact continuation and checked back edge.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192

def bodyLeftTail : Stmt := match body with
  | .seq (.seq _ tail) _ => tail
  | _ => .skip

def bodyRightTail : Stmt := match body with
  | .seq _ tail => tail
  | _ => .skip

theorem body_front_code : body = .seq (.seq front bodyLeftTail) bodyRightTail := rfl

 theorem whitespace_body_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals)
    (distinct : CellDistinct c.frame)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (space : spaceByte (byteAt a c.state.mem cursor) = true) :
    ∃ t, Checked lexerS3 a body c .continueLoop [] t ∧ t.frame = c.frame ∧
      ReadEffect scanReadonly c.frame c.state t.state ∧
      ScanInvariant a t initial current start finish (cursor+1) available ∧
      Inputs t [("end@1289",u64 finish)] ∧
      (∀ mode, loopExit mode t.todo = loopExit mode c.todo) ∧
      finish-(cursor+1) < finish-cursor := by
  let entry := { c with todo := .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo }
  obtain ⟨t,checked,frame,effect,afterInv,stack,rank⟩ :=
    front_whitespace_checked a entry initial current start finish cursor available
      shape distinct inv endRead inside space
  have inner : Checked lexerS3 a (.seq front bodyLeftTail)
      { c with todo := .stmt bodyRightTail :: c.todo } .continueLoop [] t :=
    checked_seq_exit checked (by decide)
  have outer : Checked lexerS3 a body c .continueLoop [] t := by
    rw [body_front_code]
    exact checked_seq_exit inner (by decide)
  have afterEnd : Inputs t [("end@1289",u64 finish)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    rw [frame]
    have preserved :=  effect.1.2.2.2.2.2 "end@1289" (by simp [scanReadonly])
    change c.frame.read t.state "end@1289" = .ok (u64 finish)
    have preserved' : c.frame.read t.state "end@1289" = c.frame.read c.state "end@1289" := preserved
    exact preserved'.trans (endRead ("end@1289",u64 finish) (by simp))
  refine ⟨t,outer,frame,effect,afterInv,afterEnd,?_,rank⟩
  intro mode
  simpa only [entry,loopExit] using stack mode

 theorem whitespace_back_edge (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (rest : List Task)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals)
    (distinct : CellDistinct c.frame)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (space : spaceByte (byteAt a c.state.mem cursor) = true)
    (continuation : c.todo = .loopNext prep condition annotation body [finish-cursor] :: rest) :
    ∃ t, ReadPath lexerS3 a scanReadonly { c with todo := .stmt body :: c.todo } t ∧
      t.frame = c.frame ∧
      ScanInvariant a t initial current start finish (cursor+1) available ∧
      Inputs t [("end@1289",u64 finish)] ∧
      t.todo = .loopHead prep condition annotation body (some [finish-cursor]) :: rest ∧
      finish-(cursor+1) < finish-cursor := by
  obtain ⟨middle,checked,frame,effect,afterInv,afterEnd,stack,rank⟩ :=
    whitespace_body_checked a c initial current start finish cursor available
      shape distinct inv endRead inside space
  have path := checked.readPath frame effect
  have pending : ∃ remaining, middle.todo = .stmt .continueLoop :: remaining := by
    cases checked.segment with | continueLoop steps pending scope => exact ⟨_,pending⟩
  obtain ⟨remaining,pending⟩ := pending
  have nearest : loopExit true remaining =
      .ok (.loopHead prep condition annotation body (some [finish-cursor]) :: rest) := by
    have same := stack true
    simpa only [pending,continuation,loopExit,↓reduceIte,Pure.pure,Except.pure] using same
  have step : step lexerS3 middle = .next
      { middle with todo := .loopHead prep condition annotation body (some [finish-cursor]) :: rest } := by
    have transition := step_continueLoop lexerS3 { middle with todo := [] } nearest
    simpa only [←pending] using transition
  exact ⟨_,path.trans (ReadPath.todoStep lexerS3 a scanReadonly middle step),
    frame,afterInv,afterEnd,rfl,rank⟩

 theorem whitespace_body_effect (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (space : spaceByte (byteAt a c.state.mem cursor) = true) :
    ∃ t, Checked lexerS3 a body c .continueLoop [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish (cursor+1) available ∧
      Effect LaserFragment.fn_934 c t (scanWrites a initial start finish) scanMutable ∧
      Inputs t [("end@1289",u64 finish)] ∧
      (∀ mode, loopExit mode t.todo = loopExit mode c.todo) ∧
      finish-(cursor+1) < finish-cursor := by
  obtain ⟨t,checked,frame,reads,afterInv,afterEnd,stack,rank⟩ :=
    whitespace_body_checked a c initial current start finish cursor available
      live.shape live.distinct inv endRead inside space
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect : Effect LaserFragment.fn_934 c t (fun _ => False) :=
    effect_of_read live frame callers (by simpa only [scan_readonly] using reads)
  have afterLive := live.after frame callers effect.2.2.1 effect.2.2.2.1
  refine ⟨t,checked,afterLive,afterInv,?_,afterEnd,stack,rank⟩
  exact (effect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)

#print axioms whitespace_body_checked
#print axioms whitespace_back_edge
#print axioms whitespace_body_effect
end Validator.Showcase.FragmentV1.Lexer.Scan
