import Validator.Showcase.LexerCore.RootRecovery.RefusalExec
import Validator.Showcase.LexerCore.RootRecovery.Admin

/-!
[inferred] A certified field program yields a root path and its exact byte
model. The caller supplies the concrete proved footprint, never a run oracle.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — field execution with caller effects.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

variable {a : EntryInput} {c : Config}

theorem memory_run (buffers : RootBuffers a c) (live : LiveFrame LaserFragment.fn_935 c)
    (reads : Inputs c env) (todo : c.todo = .stmt stmt :: rest)
    (executed : execTracked (memoryAtom (lookup a) LaserFragment.fn_935.locals protectedNames lengths)
      LaserFragment.fn_935.locals protectedNames lengths (env,c.state) stmt = .ok ((env',model),none))
    (bytes : ByteEffect writes c.state model) (covers : ∀ x, writes x → rootWrites a x) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      StoreRelation c protectedNames t.frame t.state model ∧ Symbolic.Agrees t.frame t.state env' ∧
      ByteEffect writes c.state t.state := by
  have distinct : Hoare.CellDistinct c.frame := by
    simpa only [Hoare.CellDistinct,Hoare.CoreRules.CellDistinct] using live.distinct
  obtain ⟨t,checked,frame,rel,agree⟩ := execMemory_sound
    (env := (env,c.state)) (env' := (env',model)) lexerS3 a c (lookup a) (lookup_sound buffers)
    { c with todo := rest } live.shape distinct (agrees_hoare reads)
    (storeRelation_refl c protectedNames) (lengths_sound buffers) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect := (effect_of_model live callers rel bytes).weaken covers
  have path := checked_path checked effect
  have eq := Split.restore_todo todo
  refine ⟨t,by simpa only [eq] using path,by cases checked.segment <;> assumption,effect,rel,agree,?_⟩
  simpa only [ByteEffect,rel.2.2.1,rel.2.2.2.1,rel.2.2.2.2] using bytes

theorem ref_covers (index : i < 20) : ∀ x, refWrites a i x → rootWrites a x := by
  intro x inside
  apply Or.inr (Or.inl ?_)
  simp only [refWrites,ByteRange] at inside ⊢
  omega

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
