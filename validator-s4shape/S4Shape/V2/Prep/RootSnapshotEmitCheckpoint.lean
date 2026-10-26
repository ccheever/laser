import S4Shape.V2.Prep.RootScalar
import S4Shape.V2.Prep.RootEmitCurrent
import Validator.Showcase.LexerCore.RootSnapshot.Fallback

-- @ref LLP 0002.003#118-s4-the-route — construct the declaration-recovery fallback emit admission from the actual S3 scalar prefix and its one-slot ledger.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural RootSplit.Snapshot
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {s : LexState} {count : Nat}

 theorem root_snapshot_emit_checkpoint
    (pre : RootPre a entry)
    (reached : Steps lexerS3 steps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (current : Current a c s count) (credit : Credit a s.ntok 1)
    (pending : c.todo = .stmt fallbackNewline :: tail) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      EmitSiteFacts .root a entry p (rootWrites a) := by
  have startInputs : Inputs c (fb0 s.base) := by
    intro nv member
    have eq := List.mem_singleton.mp member
    subst nv
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d1 := {c with todo := .stmt (right fallbackNewline) :: tail}
  obtain ⟨m1,h1,l1,e1,a1,k1,allocation1⟩ := root_pure_no_allocation a fbA d1 keep (Split.live_todo current.2.1 _)
    keep_params startInputs (fb_a_exec s.base)
  have i1 := snapshot_inputs a1 (xs := fb1 s.base) (by simp [fb1,fb0,Hoare.Symbolic.read,Option.toExcept])
  let d2 := {m1 with todo := .stmt (right (right fallbackNewline)) :: tail}
  obtain ⟨m2,h2,l2,e2,a2,k2,allocation2⟩ := root_pure_no_allocation a fbB d2 keep (Split.live_todo l1 _)
    keep_params i1 (fb_b_exec s.base)
  have i2 := snapshot_inputs a2 (xs := fb2 s.base) (by simp [fb2,fb1,fb0,Hoare.Symbolic.read,Option.toExcept])
  let d3 := {m2 with todo := .stmt fbCall :: tail}
  obtain ⟨m3,h3,l3,e3,a3,k3,allocation3⟩ := root_pure_no_allocation a fbC d3 keep (Split.live_todo l2 _)
    keep_params i2 (fb_c_exec s.base)
  have args := snapshot_inputs a3 (xs := [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
    ("$callArgument164",u64 s.base),("$callArgument165",u64 1)])
    (by simp [fb3,fb2,fb1,fb0,Hoare.Symbolic.read,Option.toExcept])
  have epure : Effect LaserFragment.fn_935 c m3 (fun _ => False) := e1.trans (e2.trans e3)
  have kpure : Keeps keep c m3 := k1.trans (k2.trans k3)
  have immutable := immutable_trans h1.immutable (immutable_trans h2.immutable h3.immutable)
  have ready := current_after_scalar current epure immutable (Keeps.state kpure)
  have first := source_seq_step (show c.todo = .stmt (.seq fbA (right fallbackNewline)) :: tail from pending)
  have todo1 : m1.todo = .stmt (right fallbackNewline) :: tail := by cases h1.segment; assumption
  have second := source_seq_step todo1
  have todo2 : m2.todo = .stmt (right (right fallbackNewline)) :: tail := by cases h2.segment; assumption
  have third := source_seq_step todo2
  have path := (Steps.single first).trans (h1.segment.path.trans ((Steps.single second).trans
    (h2.segment.path.trans ((Steps.single third).trans h3.segment.path))))
  have todo3 : m3.todo = .stmt fbCall :: tail := by cases h3.segment; assumption
  have todo : m3.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument162"),
    .value (.local "$callArgument163"),.value (.local "$callArgument164"),.value (.local "$callArgument165"),
    .inout (LexState.names "s@5117")] ⟨"lexer.lsr",239,9,[]⟩) :: tail := by simpa only [fb_call_shape] using todo3
  have policy := root_source_policy pre (reached.trans path) (epure.1.trans same)
  refine ⟨m3,_,path,epure.1,allocation3.trans (allocation2.trans allocation1),?_⟩
  exact root_emit_facts_from_current policy ready credit (by decide) (Nat.le_refl _)
    current.2.2.2.1.2.2.2.2.1 (by omega) (by simp) (fun _ => Nat.le_refl _) args todo

#print axioms root_snapshot_emit_checkpoint
end S4Shape.Callee
