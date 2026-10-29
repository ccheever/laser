import S6.LexSpans.RestoreSource
import S6.LexSpans.LineAux
import Validator.Showcase.LexerCore.RootRecovery.Extend

/-!
[inferred] The generic tracked-memory theorem and field certificates give a
finite safe iteration, including the actual range cursor increment.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact source recovery copy memory model.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

variable {a : EntryInput} {c t : Config} {env env' : Env}

theorem restore_body_exact (inv : CopyInv a c s count savedDepth next refusal badCol i)
    (reads : Inputs c (("j@8094",u64 i)::loopEnv a s count savedDepth next refusal badCol i))
    (inside : i < count) :
    ∃ t, Hoare.Checked lexerS3 a copyBody c .normal [] t ∧
      CopyInv a t s count savedDepth next refusal badCol (i+1) ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      Inputs t (loopEnv a s count savedDepth next refusal badCol (i+1)) ∧
      t.state.mem = (RootSplit.Recovery.copyModel a c.state i).mem ∧
      t.state.initialized = (RootSplit.Recovery.copyModel a c.state i).initialized := by
  obtain ⟨env',executed,lookups⟩ := copy_exec a c s count savedDepth next refusal badCol i
    inv.ready.buffers inv.ready.saved.2.2.2.1 inside inv.ready.saved.2.1
  have distinct : Hoare.CellDistinct c.frame := by
    simpa only [Hoare.CellDistinct,Hoare.CoreRules.CellDistinct] using inv.ready.live.distinct
  obtain ⟨t,checked,frame,rel,agree⟩ := execMemory_sound lexerS3 a c (lookup a)
    (lookup_sound inv.ready.buffers) c inv.ready.live.shape distinct (agrees_hoare reads)
    (storeRelation_refl c protectedNames) (lengths_sound inv.ready.buffers) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have bytes := copy_bytes (i := i) inv.ready.buffers (by have := inv.ready.saved.2.1; omega) c.state
  have actual : ByteEffect (slotWrites a i) c.state t.state := by
    simpa only [ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using bytes
  have effect := copy_root_effect (a := a) (i := i) inv.ready.live callers rel bytes (by have := inv.ready.saved.2.1; omega)
  have loopReads : Inputs t (loopEnv a s count savedDepth next refusal badCol (i+1)) := inputs_hoare agree lookups
  have commonReads : Inputs t (commonEnv a s count count savedDepth next refusal badCol) :=
    loopReads.append.2
  exact ⟨t,checked,extend_copy inv inside effect checked.immutable actual rel.2.2.1 rel.2.2.2.1 commonReads,
    effect,loopReads,rel.2.2.1,rel.2.2.2.1⟩

#print axioms restore_body_exact
end S6.LexSpans
