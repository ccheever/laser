import SInline.RootScalarResources
import S4Shape.V2.RootJoint.DeclarationCalls

-- @ref LLP 0002.003#118-s4-the-route — consume actual declaration-call executions and their unchanged live-state postcondition.
namespace SInline.RootDeclaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.SnapshotCopy.Declaration RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def callV : Stmt := .call ["$callResult123"] "declaration" [.buffer "b",.value (.local "pos@5780"),
  .value (.local "end@5725")] ⟨"lexer.lsr",229,38,[]⟩
def CallPost (a : EntryInput) (s : LexState) (count base : Nat) (c d t u : Config) : Prop :=
  ∃ b : Bool, Effect LaserFragment.fn_935 c t (fun _ => False) [] ∧ Effect inlineRoot d u (fun _ => False) [] ∧
    Current a t s count ∧ Stages.StatePair a (.lineTail base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧
    Inputs t [("$callResult123",.bool b)] ∧ Inputs u [("$callResult123",.bool b)]

def Calls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (s : LexState) (count base begin finish : Nat)
    (c d : Config) (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (argsF : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (argsV : Inputs d (declArgsEnv begin finish))
    (todoF : c.todo = .stmt declarationCall :: restF) (todoV : d.todo = .stmt callV :: restV),
    ∃ t u, Nonempty (S4Shape.Callee.Prefix lexerS3 a c t) ∧
      Nonempty (S4Shape.Callee.Prefix inlineProgram a d u) ∧ CallPost a s count base c d t u ∧
      t.todo = restF ∧ u.todo = restV

theorem call_pair (calls : Calls) (a : EntryInput) (c d : Config) (s : LexState) (count begin finish : Nat)
    (current : Current a c s count) (pair : Stages.StatePair a (.lineTail base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (argsF : Inputs c [("$callArgument121",u64 begin),("$callArgument122",u64 finish)])
    (argsV : Inputs d (declArgsEnv begin finish)) :
    ∃ t u, Checked lexerS3 a declarationCall c .normal [] t ∧ Checked inlineProgram a callV d .normal [] u ∧
      CallPost a s count base c d t u := by
  let cf := {c with todo := .stmt declarationCall :: c.todo}
  let dv := {d with todo := .stmt callV :: d.todo}
  obtain ⟨t,u,⟨pathF⟩,⟨pathV⟩,after,tailF',tailV'⟩ := calls a s count base begin finish cf dv
    (current_todo current _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _) ordered bound argsF argsV rfl rfl
  obtain ⟨b,effectF,effectV,currentF,paired,keepF,keepV,resultF,resultV⟩ := after
  exact ⟨t,u,⟨pathF.count,.normal pathF.steps tailF' effectF.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV' effectV.2.1,pathV.safe,pathV.immutable⟩,
    b,effectF,effectV,currentF,paired,keepF,keepV,resultF,resultV⟩

#print axioms call_pair
end SInline.RootDeclaration
