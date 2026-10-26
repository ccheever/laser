import S4Shape.V2.RootJoint.Calls
import S4Shape.V2.RootJoint.PhysicalFront

-- @ref LLP 0002.003#118-s4-the-route — close trimmed_end execution from prepared admission/resumption, leaving no helper refinement hypothesis.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory
open S4Shape.Callee (PreparedPair ResumeData)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def TrimPost (a : EntryInput) (s : LexState) (count physical next : Nat) (previous : Option (List Nat))
    (c d t u : Config) : Prop := ∃ finish, s.base ≤ finish ∧ finish ≤ physical ∧
  RootPhysical.Ready a s count [("next@5638",u64 next),("$callResult69",u64 finish)] t ∧
  Stages.StatePair a (.header previous) t u ∧
  Inputs u ([("next@5638",u64 next),("$callResult69",u64 finish)] ++ RootPhysical.env a s count) ∧
  Effect LaserFragment.fn_935 c t (fun _ => False) [] ∧ Effect shapeRoot d u (fun _ => False) []

/-- Only actual helper admission and resumed-caller facts are hypotheses.
Neither a variant call execution nor a root-stage execution is assumed. -/
def TrimCalls : Prop := ∀ a s count physical next previous c d,
  s.base ≤ physical → physical ≤ a.n →
  RootPhysical.Ready a s count
    [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] c →
  Stages.StatePair a (.header previous) c d →
  Inputs d ([("next@5638",u64 next),("physical_end@5453",u64 physical)] ++ RootPhysical.env a s count) →
  ∀ restF restV, c.todo = .stmt RootPhysical.trimCall :: restF → d.todo = .stmt trimCall :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_950 LaserFragment.fn_950 S4Shape.Callee.TrimmedPre c d,
    setup.entry.af = a ∧ setup.entry.av = a ∧
    ResumeData setup (fun _ _ _ => False) [] (TrimPost a s count physical next previous c d)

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
  obtain ⟨setup,inputF,inputV,resume⟩ := calls a s count physical next previous c d ordered bound ready pair inputs
    restF restV todoF todoV
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,⟨finish,lower,upper,ready,pair,inputs,effectF,effectV⟩,tailF,tailV⟩ :=
    read_call trimmed_refines setup inputF inputV resume
  have restF' : setup.frozen.rest = restF := (List.cons.inj (setup.frozen.todo.symm.trans todoF)).2
  have restV' : setup.variant.rest = restV := (List.cons.inj (setup.variant.todo.symm.trans todoV)).2
  exact ⟨t,u,finish,
    ⟨pathF.count,pathF.steps,pathF.safe,pathF.immutable,effectF.weaken (fun _ impossible => impossible.elim)⟩,
    ⟨⟨pathV.count,pathV.steps,CallLockstep.effect_bytes (effectV.weaken (fun _ impossible => impossible.elim))⟩⟩,
    lower,upper,ready,pair,inputs,tailF.trans restF',tailV.trans restV'⟩

#print axioms trim_call
end S4Shape.V2.RootJoint.Physical
