import S4Shape.V2.Prep.SourceSyntax
import S4Shape.V2.Prep.ResourceRows
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationPrep

-- @ref LLP 0002.003#118-s4-the-route — construct declaration's original admission at its executed short-circuit call arm, preserving the source's actual line coordinates.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit.Snapshot RootSplit.Structural
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {begin finish : Nat}

 theorem root_declaration_checkpoint
    (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (live : LiveFrame LaserFragment.fn_935 c)
    (ordered : begin ≤ finish) (upper : finish ≤ a.n)
    (coords : Inputs c (declArgsEnv begin finish))
    (pending : c.todo = .stmt declarationCallBranch :: tail) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      SizeSiteFacts .declaration LaserFragment.fn_935 [] a entry p := by
  let d := {c with todo := .stmt (.seq declarationCall declResult) :: tail}
  have agree0 : Hoare.Symbolic.Agrees d.frame d.state (declArgsEnv begin finish) := by
    simpa only [Hoare.Symbolic.Agrees,Hoare.Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read]
      using (agrees_of_inputs (c := d) coords)
  obtain ⟨m,args,frame0,effect,agree⟩ := Hoare.Symbolic.exec_sound lexerS3 a declArgs d
    live.shape live.distinct agree0 (Hoare.Symbolic.noLengths_sound d.frame d.state) (decl_args_exec begin finish)
  have arguments : Inputs m [("$callArgument121",u64 begin),("$callArgument122",u64 finish)] := by
    apply snapshot_inputs agree
    simp [declArgsAfter,declArgsEnv,Hoare.Symbolic.read,Option.toExcept]
  have first := source_seq_step pending
  have mTodo : m.todo = .stmt (.seq declarationCall declResult) :: tail := by cases args.segment; assumption
  have second := source_seq_step mTodo
  let target := {m with todo := .stmt declarationCall :: .stmt declResult :: tail}
  have path := (Steps.single first).trans (args.segment.path.trans (Steps.single second))
  have frame : target.frame = c.frame := frame0
  have policy := root_source_policy pre (reached.trans path) (frame.trans same)
  refine ⟨target,_,path,frame,effect.1,?_⟩
  apply sizeSiteFacts_of_arguments .declaration policy
  exact ⟨"$callArgument121","$callArgument122","$callResult123",⟨"lexer.lsr",229,38,[]⟩,_,begin,finish,rfl,
    arguments ("$callArgument121",u64 begin) (by simp),arguments ("$callArgument122",u64 finish) (by simp),ordered,upper⟩

#print axioms root_declaration_checkpoint
end S4Shape.Callee
