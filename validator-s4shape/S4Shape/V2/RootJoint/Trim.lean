import S4Shape.V2.RootJoint.Calls
import S4Shape.V2.RootJoint.PhysicalFront

-- @ref LLP 0002.003#118-s4-the-route — consume actual trimmed_end execution and preserve the existing path and byte-prefix result.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def TrimPost (a : EntryInput) (s : LexState) (count physical next : Nat) (previous : Option (List Nat))
    (c d t u : Config) : Prop := ∃ finish, s.base ≤ finish ∧ finish ≤ physical ∧
  RootPhysical.Ready a s count [("next@5638",u64 next),("$callResult69",u64 finish)] t ∧
  Stages.StatePair a (.header previous) t u ∧
  Inputs u ([("next@5638",u64 next),("$callResult69",u64 finish)] ++ RootPhysical.env a s count) ∧
  Effect LaserFragment.fn_935 c t (fun _ => False) [] ∧ Effect shapeRoot d u (fun _ => False) []

/-- Actual helper execution, with only the live caller state restored. -/
def TrimCalls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (s : LexState) (count physical next : Nat)
    (previous : Option (List Nat)) (c d : Config) (ordered : s.base ≤ physical) (bound : physical ≤ a.n)
    (ready : RootPhysical.Ready a s count
      [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] c)
    (pair : Stages.StatePair a (.header previous) c d)
    (inputs : Inputs d ([("next@5638",u64 next),("physical_end@5453",u64 physical)] ++ RootPhysical.env a s count))
    (todoF : c.todo = .stmt RootPhysical.trimCall :: restF) (todoV : d.todo = .stmt trimCall :: restV),
    ∃ t u, Nonempty (S4Shape.Callee.Prefix lexerS3 a c t) ∧
      Nonempty (S4Shape.Callee.Prefix shapeProgram a d u) ∧ TrimPost a s count physical next previous c d t u ∧
      t.todo = restF ∧ u.todo = restV

theorem trim_call (calls : TrimCalls) (a : EntryInput) (s : LexState) (count physical next : Nat)
    (previous : Option (List Nat)) (c d : Config)
    (ordered : s.base ≤ physical) (bound : physical ≤ a.n)
    (ready : RootPhysical.Ready a s count
      [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] c)
    (pair : Stages.StatePair a (.header previous) c d)
    (inputs : Inputs d ([("next@5638",u64 next),("physical_end@5453",u64 physical)] ++ RootPhysical.env a s count))
    (todoF : c.todo = .stmt RootPhysical.trimCall :: restF) (todoV : d.todo = .stmt trimCall :: restV) :
    ∃ t u finish, RootSplit.Path a c t ∧ Nonempty (ByteLockstep.Prefix (rootWrites a) d u) ∧
      s.base ≤ finish ∧ finish ≤ physical ∧
      RootPhysical.Ready a s count [("next@5638",u64 next),("$callResult69",u64 finish)] t ∧
      Stages.StatePair a (.header previous) t u ∧
      Inputs u ([("next@5638",u64 next),("$callResult69",u64 finish)] ++ RootPhysical.env a s count) ∧
      t.todo = restF ∧ u.todo = restV := by
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,⟨finish,lower,upper,ready,pair,inputs,effectF,effectV⟩,tailF,tailV⟩ :=
    calls a s count physical next previous c d ordered bound ready pair inputs todoF todoV
  exact ⟨t,u,finish,
    ⟨pathF.count,pathF.steps,pathF.safe,pathF.immutable,effectF.weaken (fun _ impossible => impossible.elim)⟩,
    ⟨⟨pathV.count,pathV.steps,CallLockstep.effect_bytes (effectV.weaken (fun _ impossible => impossible.elim))⟩⟩,
    lower,upper,ready,pair,inputs,tailF,tailV⟩

#print axioms trim_call
end S4Shape.V2.RootJoint.Physical
