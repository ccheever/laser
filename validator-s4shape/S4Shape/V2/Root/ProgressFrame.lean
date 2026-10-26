import S4Shape.V2.EntryShape
import S4Shape.V2.Root.ProgressEntry
import S4Shape.V2.Local
import S4Shape.V2.Root.ProgressSubst

/-!
[observed] The call-rank condition in FrameReady already excludes suspended
callers at root. Only the pending-body premise needed an interface repair.
-- @ref LLP 0002.003#118-s4-the-route — preserve root frame metadata through both cleanup passes.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules

theorem compact_name (fn : Function) : (Rewrite.compact fn).name = fn.name := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  rfl

theorem scan_name (fn : Function) : (Rewrite.scanLocals fn).name = fn.name := by
  unfold Rewrite.scanLocals
  simp only [Id.run,Pure.pure,compact_name]

theorem shape_root_name : shapeRoot.name = "lex_spans" := by
  simp only [shapeRoot,S4Shape.shapeRoot,scan_name]
  rfl

theorem call_rank_le_four (name : Name) : callRank name ≤ 4 := by
  unfold callRank
  split <;> decide

theorem root_ready_callers_empty (fn : Function) (c : Config)
    (name : fn.name = "lex_spans") (ready : FrameReady fn c) : c.callers = [] := by
  obtain ⟨_,_,_,_,_,_,_,_,_,ranks⟩ := ready
  cases callers : c.callers with
  | nil => rfl
  | cons caller rest =>
    have rank := ranks caller (by simp [callers])
    rw [name] at rank
    have maximum := call_rank_le_four caller.frame.function
    change 4 < callRank caller.frame.function at rank
    omega

theorem variant_root_callers_empty
    (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d) : d.callers = [] :=
  root_ready_callers_empty shapeRoot d shape_root_name entries.variantReady

theorem ready_read_is_formal (fn : Function) (c : Config) (ready : FrameReady fn c)
    (name : Name) (value : Value) (read : c.frame.read c.state name = .ok value) :
    name ∈ fn.params.flatMap paramNames := by
  obtain ⟨_,_,_,_,_,_,_,unassigned,_,_⟩ := ready
  cases found : c.frame.binding name with
  | error message => simp [Frame.read,found,Bind.bind,Except.bind] at read
  | ok binding =>
    by_cases formal : name ∈ fn.params.flatMap paramNames
    · exact formal
    · have bindingName := CoreRules.binding_name found
      have empty := unassigned binding (CoreRules.binding_member found) (by simpa only [bindingName] using formal)
      simp [Frame.read,found,empty,Option.toExcept,Bind.bind,Except.bind] at read

theorem initial_subst_reads (entries : EntryPair fn vn visible c d) (env : Rewrite.Env)
    (formals : ∀ name ∈ fn.params.flatMap paramNames, env.lookup name = none) :
    PureReplay.SubstReads env c.frame c.state d.frame d.state := by
  intro name value read
  have formal := ready_read_is_formal fn c entries.frozenReady name value read
  have readV := (entries.formals name formal).symm.trans read
  simpa only [formals name formal,Option.getD,eval] using readV

/-- The constant environment is the exact expression used by scanLocals. -/
def constantEnv (fn : Function) : Rewrite.Env :=
  (Rewrite.literalDefs fn.body []).filterMap fun (name,values) =>
    if name.startsWith "$" && !(Lower.FragmentV1.addressTaken fn.body).contains name then
      match values with | [some value] => some (name,Expr.lit value) | _ => none
    else none

theorem constant_env_temporaries (fn : Function) (name : Name) (e : Expr)
    (member : (name,e) ∈ constantEnv fn) : name.startsWith "$" = true := by
  obtain ⟨⟨key,values⟩,_member,selected⟩ := List.mem_filterMap.mp member
  dsimp only at selected
  split at selected
  · rename_i allowed
    have temporary := (Bool.and_eq_true_iff.mp allowed).1
    split at selected
    · cases Option.some.inj selected
      exact temporary
    · contradiction
  · contradiction

theorem initial_root_subst_reads (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d)
    (env : Rewrite.Env) (temporary : ∀ name e, (name,e) ∈ env → name.startsWith "$" = true) :
    PureReplay.SubstReads env c.frame c.state d.frame d.state := by
  apply initial_subst_reads entries env
  intro name member
  have nonTemporary : name.startsWith "$" = false := by
    change name ∈ ["n@4773","tok_cap@4807"] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> decide +kernel
  cases lookup : env.lookup name with
  | none => rfl
  | some expression =>
    obtain ⟨before,after,split,_⟩ := List.lookup_eq_some_iff.mp lookup
    have inEnv : (name,expression) ∈ env := by rw [split]; simp
    have impossible := temporary name expression inEnv
    rw [nonTemporary] at impossible
    contradiction

theorem initial_root_constants (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d) :
    PureReplay.SubstReads (constantEnv LaserFragment.fn_935) c.frame c.state d.frame d.state :=
  initial_root_subst_reads entries _ (constant_env_temporaries _)

#print axioms variant_root_callers_empty
#print axioms initial_root_constants
end S4Shape.V2.RootProgress
