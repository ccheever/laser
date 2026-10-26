import S4Shape.V2.RootJoint.PopPrepare

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — expose only the continuation after the completely replayed pop loop.
namespace S4Shape.V2.RootJoint.Indentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan

def TailReplay : Prop := ∀ (a : EntryInput) (c d : Config) (l : Line) (s : LexState)
    (depth kept popped : Nat) (flag : Bool),
    PoppedReady a c l s depth kept popped flag → Stages.StatePair a (.afterSnapshot l.header.s.base) c d →
    Inputs d (popTestEnv kept popped (l.pos-s.base) l.header.count flag) →
    d.todo = .stmt afterPopV :: ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n) →
    Inputs c [("refusal@6753",u32 0),("bad_col@6782",u32 1)] →
    Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)] →
    s.depth=0 → l.pos-s.base < 2^64 → Ledger a s l.header.count →
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧
      JointStages.Aligned a (.recovery l.header.s.base) t u

theorem replay_of_tail (tail : TailReplay) : PopReplay := by
  intro a c d l s depth ready pair zeroV todoV flat tab smaller
  obtain ⟨p,q,kept,popped,flag,pathF,pathV,poppedReady,paired,qInputs,qTodo,codesF,codesV⟩ :=
    prepare a c d l s depth ready pair zeroV todoV flat tab smaller
  obtain ⟨t,u,⟨last⟩,final⟩ := tail a p q l s depth kept popped flag poppedReady paired qInputs qTodo codesF codesV
    flat (changed_indent_bound ready) ready.2.2.2.2.2.2.2.2.1
  exact ⟨t,u,⟨⟨pathF.count+last.count,by have := last.positive; omega,pathF.steps.trans last.frozen,
    (⟨pathV.count,pathV.steps,CallLockstep.effect_bytes pathV.effect⟩ : ByteLockstep.Prefix (rootWrites a) d q).trans last.variant⟩⟩,final⟩

#print axioms replay_of_tail
end S4Shape.V2.RootJoint.Indentation.Pop
