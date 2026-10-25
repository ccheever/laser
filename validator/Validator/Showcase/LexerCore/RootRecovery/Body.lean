import Validator.Showcase.LexerCore.RootRecovery.Extend

/-!
[inferred] The generic tracked-memory theorem and field certificates give a
finite safe iteration, including the actual range cursor increment.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — concrete snapshot-copy body.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

variable {a : EntryInput} {c t : Config} {env env' : Env}

theorem agrees_hoare (reads : Inputs c env) : Hoare.Symbolic.Agrees c.frame c.state env := by
  have agree := Lexer.agrees_of_inputs reads
  simpa only [Hoare.Symbolic.Agrees,Hoare.CoreRules.Symbolic.Agrees,
    Hoare.Symbolic.read,Hoare.CoreRules.Symbolic.read] using agree

theorem inputs_hoare (agree : Hoare.Symbolic.Agrees c.frame c.state env)
    (lookups : ∀ nv ∈ env', Symbolic.read env nv.1 = .ok nv.2) : Inputs c env' :=
  fun nv member => agree nv.1 nv.2 (lookups nv member)

theorem checked_path (checked : Hoare.Checked lexerS3 a stmt c .normal [] t)
    (effect : Effect LaserFragment.fn_935 c t (rootWrites a)) :
    Path a { c with todo := .stmt stmt :: c.todo } t :=
  ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,effect⟩

theorem body_checked (inv : CopyInv a c s count savedDepth next refusal badCol i)
    (reads : Inputs c (("j@8094",u64 i)::loopEnv a s count savedDepth next refusal badCol i))
    (inside : i < count) :
    ∃ t, Hoare.Checked lexerS3 a copyBody c .normal [] t ∧
      CopyInv a t s count savedDepth next refusal badCol (i+1) ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      Inputs t (loopEnv a s count savedDepth next refusal badCol (i+1)) := by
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
    effect,loopReads⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
