import S4Shape.V2.RootJoint.DepthPair

-- @ref LLP 0002.003#118-s4-the-route — consume only actual prepared declaration-call entry and resume facts.
namespace S4Shape.V2.RootJoint.SnapshotCopy.Declaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit Snapshot Structural
open S4Shape.Callee (PreparedPair ResumeData)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def callV : Stmt := .call ["$callResult123"] "declaration" [.buffer "b",.value (.local "pos@5780"),
  .value (.local "end@5725")] ⟨"lexer.lsr",229,38,[]⟩
def CallPost (a : EntryInput) (s : LexState) (count base : Nat) (c d t u : Config) : Prop :=
  ∃ b : Bool, Effect LaserFragment.fn_935 c t (fun _ => False) [] ∧ Effect shapeRoot d u (fun _ => False) [] ∧
    Current a t s count ∧ Stages.StatePair a (.lineTail base) t u ∧ Keeps keep c t ∧ Keeps keep d u ∧
    Inputs t [("$callResult123",.bool b)] ∧ Inputs u [("$callResult123",.bool b)]

def Calls : Prop := ∀ a c d s count base begin finish,
  Current a c s count → Stages.StatePair a (.lineTail base) c d → begin ≤ finish → finish ≤ a.n →
  Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)] → Inputs d (declArgsEnv begin finish) →
  ∀ restF restV, c.todo = .stmt declarationCall :: restF → d.todo = .stmt callV :: restV →
  ∃ setup : PreparedPair shapeProgram LaserFragment.fn_948 LaserFragment.fn_948 S4Shape.Callee.DeclarationPre c d,
    setup.entry.af = a ∧ setup.entry.av = a ∧ ResumeData setup (fun _ _ _ => False) [] (CallPost a s count base c d)

theorem call_pair (calls : Calls) (a : EntryInput) (c d : Config) (s : LexState) (count begin finish : Nat)
    (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c d)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (argsF : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (argsV : Inputs d (declArgsEnv begin finish)) :
    ∃ t u, Checked lexerS3 a declarationCall c .normal [] t ∧ Checked shapeProgram a callV d .normal [] u ∧
      CallPost a s count base c d t u := by
  let cf := {c with todo := .stmt declarationCall :: c.todo}
  let dv := {d with todo := .stmt callV :: d.todo}
  obtain ⟨setup,inputF,inputV,resume⟩ := calls a cf dv s count base begin finish (current_todo current _)
    (AttributeStep.pair_todo pair _ _) ordered bound argsF argsV c.todo d.todo rfl rfl
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,after,tailF,tailV⟩ := prepared_call declaration_refines setup inputF inputV resume
  obtain ⟨b,effectF,effectV,currentF,paired,keepF,keepV,resultF,resultV⟩ := after
  have tailF' : t.todo = c.todo := tailF.trans (List.cons.inj setup.frozen.todo.symm).2
  have tailV' : u.todo = d.todo := tailV.trans (List.cons.inj setup.variant.todo.symm).2
  exact ⟨t,u,⟨pathF.count,.normal pathF.steps tailF' effectF.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV' effectV.2.1,pathV.safe,pathV.immutable⟩,
    b,effectF,effectV,currentF,paired,keepF,keepV,resultF,resultV⟩

#print axioms call_pair
end S4Shape.V2.RootJoint.SnapshotCopy.Declaration
