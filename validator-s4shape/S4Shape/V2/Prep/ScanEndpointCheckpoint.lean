import S4Shape.V2.Prep.InvariantSites
import Validator.Showcase.LexerCore.ScanIdentPunct.VendorAtoms
import Validator.Showcase.LexerCore.ScanIdentPunct.IdentifierAtoms

-- @ref LLP 0002.003#118-s4-the-route — both endpoint helper admissions follow from the existing scan invariant and executed argument copies; destination policy is recovered from source reachability.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {initial current : LexState}
  {start finish cursor available : Nat}

 def endpointSizeHelper : EndpointHelper → SizeHelper
  | .ident => .ident
  | .vendor => .vendor

 def endpointArgs : EndpointHelper → Stmt
  | .ident => identifierArgs
  | .vendor => vendorArgs

 def endpointResult : EndpointHelper → Stmt
  | .ident => identifierResult
  | .vendor => vendorResult

 def endpointBranch (which : EndpointHelper) : Stmt :=
   .seq (endpointArgs which) (.seq (endpointStatement which) (endpointResult which))

 theorem endpoint_branches_exact : endpointBranch .ident = identifierYes ∧ endpointBranch .vendor = vendorYes := ⟨rfl,rfl⟩

 theorem endpoint_args_exec (which : EndpointHelper) (cursor finish : Nat) :
    ∃ env, CoreRules.Symbolic.exec LaserFragment.fn_934.locals scanKeep CoreRules.Symbolic.noLengths
      [("i@1393",u64 cursor),("end@1289",u64 finish)] (endpointArgs which) = .ok (env,none) ∧
      CoreRules.Symbolic.read env (endpointSite which).firstArgument = .ok (u64 cursor) ∧
      CoreRules.Symbolic.read env (endpointSite which).lastArgument = .ok (u64 finish) := by
  cases which with
  | ident =>
    obtain ⟨env,exec,has⟩ := identifier_args_exec cursor finish
    exact ⟨env,exec,has ("$callArgument69",u64 cursor) (by simp),has ("$callArgument70",u64 finish) (by simp)⟩
  | vendor =>
    obtain ⟨env,exec,has⟩ := vendor_args_exec cursor finish
    exact ⟨env,exec,has ("$callArgument38",u64 cursor) (by simp),has ("$callArgument39",u64 finish) (by simp)⟩

 theorem scan_endpoint_checkpoint (which : EndpointHelper)
    (pre : ScanPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : c.frame.read c.state "end@1289" = .ok (u64 finish))
    (pending : c.todo = .stmt (endpointBranch which) :: tail) :
    ∃ p n, Steps lexerS3 n c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      SizeSiteFacts (endpointSizeHelper which) LaserFragment.fn_934 scanMutable a entry p := by
  let base := {c with todo := .stmt (.seq (endpointStatement which) (endpointResult which)) :: tail}
  have inputs : Inputs base [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
    · exact endRead
  obtain ⟨env,exec,read0,read1⟩ := endpoint_args_exec which cursor finish
  obtain ⟨q,args,frame,effect,agree⟩ := CoreRules.Symbolic.exec_sound lexerS3 a (endpointArgs which) base
    live.shape live.distinct (agrees_of_inputs inputs) (CoreRules.Symbolic.noLengths_sound base.frame base.state) exec
  have first := source_seq_step pending
  have qTodo : q.todo = .stmt (.seq (endpointStatement which) (endpointResult which)) :: tail := by cases args.segment; assumption
  have second := source_seq_step qTodo
  let target := {q with todo := .stmt (endpointStatement which) :: .stmt (endpointResult which) :: tail}
  have path := (Steps.single first).trans (args.segment.path.trans (Steps.single second))
  have policy := scan_source_policy pre (reached.trans path) (frame.trans same)
  have lower : cursor ≤ finish := inv.2.2.2.2.2.1
  have upper : finish ≤ a.n := inv.2.2.2.2.2.2.1
  refine ⟨target,_,path,frame,effect.1,?_⟩
  apply sizeSiteFacts_of_arguments (endpointSizeHelper which) policy
  have pending' : target.todo = .stmt (endpointStatement which) :: .stmt (endpointResult which) :: tail := rfl
  have firstRead := agree _ _ read0
  have lastRead := agree _ _ read1
  cases which <;>
    exact ⟨_,_,_,_,_,cursor,finish,pending',firstRead,lastRead,lower,upper⟩

#print axioms scan_endpoint_checkpoint
end S4Shape.Callee
