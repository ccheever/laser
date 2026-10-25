import Validator.Showcase.LexerCore.RootPhysical.Common
import Validator.Showcase.FragmentV1Rules.SummaryCalls

/-!
[inferred] Use C's allocating read effect to compose local updates, cursor
loops and read-only helper calls without constraining their allocated cells.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain real caller effects across helper allocation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open RootSplit (Current)
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

abbrev AllocRead := Hoare.AllocReadEffect

theorem alloc_restrict (h : AllocRead larger f s t) (sub : ∀ n ∈ smaller, n ∈ larger) :
    AllocRead smaller f s t :=
  ⟨h.grows,h.memory,h.initialized,h.outside,fun n hn => h.params n (sub n hn),h.fresh,h.reads⟩

theorem alloc_of_read (h : ReadEffect names f s t) : AllocRead names f s t :=
  Hoare.AllocReadEffect.of_read h

theorem alloc_live (live : LiveFrame fn c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocRead names c.frame c.state t.state) :
    LiveFrame fn t :=
  live.after frame callers effect.grows (effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh)

theorem alloc_inputs (h : Inputs c xs) (frame : t.frame = c.frame)
    (effect : AllocRead names c.frame c.state t.state)
    (includes : ∀ nv ∈ xs, nv.1 ∈ names) : Inputs t xs := by
  intro nv member
  rw [frame,effect.params nv.1 (includes nv member)]
  exact h nv member

theorem alloc_current (h : Current a c s count) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocRead keep c.frame c.state t.state) :
    Current a t s count := by
  rcases h with ⟨buf,live,scope,bounded,reads,tokens,refusals⟩
  exact ⟨root_buffers_same buf frame effect.memory effect.initialized,
    alloc_live live frame callers effect,callers.trans scope,bounded,
    alloc_inputs reads frame effect (by simp [keep,LexState.names,LexState.values]),
    tokenPrefix_of_same_bytes tokens effect.memory effect.initialized,
    refusal_same refusals effect.memory effect.initialized⟩

structure SegmentRun (a : EntryInput) (stmt : Stmt) (c : Config) (exit_ : ControlExit) (t : Config) : Prop where
  checked : Checked lexerS3 a stmt c exit_ [] t
  frame : t.frame = c.frame
  callers : t.callers = c.callers
  effect : AllocRead rootParams c.frame c.state t.state
  stack : ∀ mode, loopExit mode t.todo = loopExit mode c.todo

theorem SegmentRun.of_read (h : Checked lexerS3 a stmt c .normal [] t)
    (frame : t.frame = c.frame) (effect : ReadEffect names c.frame c.state t.state)
    (includes : ∀ n ∈ rootParams, n ∈ names) : SegmentRun a stmt c .normal t := by
  have callers : t.callers = c.callers := by cases h.segment <;> assumption
  refine ⟨h,frame,callers,alloc_restrict (alloc_of_read effect) includes,?_⟩
  intro mode
  cases h.segment with
  | normal _ rest _ => rw [rest]

theorem SegmentRun.of_local (h : Checked lexerS3 a stmt c .normal [] t)
    (frame : t.frame = c.frame) (effect : LocalEffect c.frame rootParams c.state t.state) :
    SegmentRun a stmt c .normal t :=
  .of_read h frame (ReadEffect.localUpdate effect) (fun _ h => h)

theorem SegmentRun.effect_complete (h : SegmentRun a stmt c exit_ t)
    (live : LiveFrame LaserFragment.fn_935 c) : Effect LaserFragment.fn_935 c t (fun _ => False) := by
  refine ⟨h.frame,h.callers,h.effect.grows,
    h.effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh,?_,?_,h.effect.outside,?_,?_⟩
  · intro addr _; exact ⟨congrFun h.effect.memory addr,congrFun h.effect.initialized addr⟩
  · intro addr hi; simpa only [h.effect.initialized] using hi
  · intro n hn _
    rw [h.frame]
    exact h.effect.params n (by simpa only [params_shape] using hn)
  · obtain ⟨delta,trace,reads⟩ := h.effect.reads
    refine ⟨delta,trace,?_⟩
    intro e he hw j hj
    have zero := reads e he hw
    omega

theorem SegmentRun.path (h : SegmentRun a stmt c exit_ t)
    (live : LiveFrame LaserFragment.fn_935 c) :
    RootSplit.Path a {c with todo := .stmt stmt :: c.todo} t := by
  refine ⟨h.checked.count,h.checked.segment.path,h.checked.safe,h.checked.immutable,?_⟩
  exact (h.effect_complete live).weaken (fun _ h => False.elim h)

theorem SegmentRun.seq (first : SegmentRun a left {c with todo := .stmt right :: c.todo} .normal middle)
    (second : SegmentRun a right {middle with todo := c.todo} exit_ t) :
    SegmentRun a (.seq left right) c exit_ t := by
  exact ⟨checked_seq first.checked second.checked,second.frame.trans first.frame,
    second.callers.trans first.callers,
    first.effect.trans (by simpa only [first.frame] using second.effect),second.stack⟩

theorem SegmentRun.seq_exit (first : SegmentRun a left {c with todo := .stmt right :: c.todo} exit_ t)
    (early : exit_ ≠ .normal) : SegmentRun a (.seq left right) c exit_ t :=
  ⟨checked_seq_exit first.checked early,first.frame,first.callers,first.effect,
    fun mode => by simpa only [loopExit] using first.stack mode⟩

def Stable (P : Config → Prop) : Prop := ∀ c todo, P c → P {c with todo := todo}
def Normal (a : EntryInput) (P : Config → Prop) (stmt : Stmt) (Q : Config → Prop) : Prop :=
  ∀ c, P c → ∃ t, SegmentRun a stmt c .normal t ∧ Q t

theorem normal_seq (first : Normal a P left Q) (second : Normal a Q right R)
    (preStable : Stable P) (midStable : Stable Q) : Normal a P (.seq left right) R := by
  intro c pre
  obtain ⟨middle,firstRun,mid⟩ := first {c with todo := .stmt right :: c.todo} (preStable _ _ pre)
  obtain ⟨t,secondRun,post⟩ := second {middle with todo := c.todo} (midStable _ _ mid)
  exact ⟨t,firstRun.seq secondRun,post⟩

end Validator.Showcase.FragmentV1.Lexer.RootPhysical
