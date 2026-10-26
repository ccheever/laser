import S4Shape.V2.RootJoint.DirectContract
import S4Shape.V2.RootJoint.PreparedCalls
import S4Shape.V2.RootJoint.ManualPair

-- @ref LLP 0002.003#118-s4-the-route — consume actual fallback emit execution with the original live-state postcondition.
namespace S4Shape.V2.RootJoint.SnapshotCopy.Declaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def fallbackCall : Stmt := .call [] "emit" [.buffer "toks",.value (.lit (u32 6)),.value (.local "s@5117.base"),
  .value (.local "s@5117.base"),.value (.lit (u64 1)),.inout (LexState.names "s@5117")] ⟨"lexer.lsr",239,9,[]⟩

def EmitPost (a : EntryInput) (s : LexState) (count paid base : Nat) (c d t u : Config) : Prop :=
  Effect LaserFragment.fn_935 c t (rootWrites a) ∧ Effect shapeRoot d u (rootWrites a) ∧
  Current a t (emitted s) count ∧ IndentStack a t a.scratch count paid ∧
  Stages.StatePair a (.lineTail base) t u ∧ Keeps manualKeep c t ∧ Keeps manualKeep d u

def EmitCalls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (c d : Config) (s : LexState) (count paid base : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) (pair : Stages.StatePair a (.lineTail base) c d)
    (arguments : Inputs c [("$callArgument162",u32 6),("$callArgument163",u64 s.base),
      ("$callArgument164",u64 s.base),("$callArgument165",u64 1)])
    (todoF : c.todo = .stmt fbCall :: restF)
    (todoV : d.todo = .stmt fallbackCall :: restV),
    DirectCalls.Resumed a c d (EmitPost a s count paid base c d) restF restV

theorem emit_call (calls : EmitCalls) (a : EntryInput) (c d : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid) (credit : Credit a s.ntok 1)
    (pair : Stages.StatePair a (.lineTail base) c d)
    (arguments : Inputs c [("$callArgument162",u32 6),("$callArgument163",u64 s.base),("$callArgument164",u64 s.base),("$callArgument165",u64 1)]) :
    ∃ t u, Checked lexerS3 a fbCall c .normal [] t ∧ Checked shapeProgram a fallbackCall d .normal [] u ∧
      EmitPost a s count paid base c d t u := by
  let cf := {c with todo := .stmt fbCall :: c.todo}
  let dv := {d with todo := .stmt fallbackCall :: d.todo}
  obtain ⟨t,u,pathF,pathV,after,tailF',tailV'⟩ := calls a cf dv s count paid base
    (current_todo current _) stack credit (AttributeStep.pair_todo pair _ _) arguments rfl rfl
  exact ⟨t,u,⟨pathF.count,.normal pathF.steps tailF' after.1.2.1,pathF.safe,pathF.immutable⟩,
    ⟨pathV.count,.normal pathV.steps tailV' after.2.1.2.1,pathV.safe,pathV.immutable⟩,after⟩

#print axioms emit_call
end S4Shape.V2.RootJoint.SnapshotCopy.Declaration
