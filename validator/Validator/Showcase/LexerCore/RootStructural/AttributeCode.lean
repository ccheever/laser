import Validator.Showcase.LexerCore.RootStructural.StoreEffects
import Validator.Showcase.FragmentV1Rules.TrackedEval
import Validator.Showcase.LexerCore.Rules.Arithmetic

/-! [observed] Symbolic certificates for the frozen attribute-clear iteration.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain each guard and store in the original loop.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem sym_read_cons (env : Env) (n m : Name) (v : Value) :
    read ((n,v)::env) m = if n = m then .ok v else read env m := by
  by_cases eq : n = m
  · subst m; simp [Symbolic.read,Option.toExcept]
  · have ne : (n == m) = false := by simpa using eq
    simp [Symbolic.read,List.find?,eq,ne,Option.toExcept]

def keep : List Name := ["n@4773","tok_cap@4807","s@5117.ntok","s@5117.nref",
  "s@5117.depth","s@5117.line","s@5117.base","s@5117.seen","s@5117.first","s@5117.second",
  "count@5214","pos@5780","end@5725","next@5638","tab@5805","consumed@5293",
  "saved_count@6571","saved_depth@6599","indent@6095","refusal@6753","bad_col@6782"]

def bodyEnv (env : Env) (i : Nat) : Env :=
  [("$rangeCursor306",u64 (i+1)),("$assignmentRhs308",.bool false),("$index307",u64 i)] ++ env

theorem attr_body_exec (a : EntryInput) (model : State) (i : Nat) (env : Env)
    (index : i < 5793) (hj : read env "j@8550" = .ok (u64 i))
    (hi : read env "$rangeCursor306" = .ok (u64 i)) :
    execTracked (storeAtom (attrLookup a) levelLengths) LaserFragment.fn_935.locals keep levelLengths
      (env,model) attrBody = .ok ((bodyEnv env i,
        storedState model (levelBuffer a) attrField (levelAddress a i 8) (.bool false)
          ⟨"lexer.lsr",311,11,[]⟩),none) := by
  have sum : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simp only [u64,CoreRules.unsigned_add]
    rw [← BitVec.ofNat_add]
  dsimp only [u64] at sum
  have safe := CoreRules.safe_size_add i 1 (by omega)
  simp [attrBody,attrLoop,attrYes,attributes,success,recovery,right,left,afterSnapshot,lineTail,body,outer,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,
    execTracked,storeAtom,attrLookup,attrField,levelLengths,keep,bodyEnv,Symbolic.eval,
    sym_read_cons,hj,hi,CoreRules.unsigned_lt,u64,Ty.accepts,Value.asNat,Value.asBool,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,
    Width.bits,Nat.mod_eq_of_lt (show i < 2^64 by omega),index,safe,sum]
  rfl

#print axioms attr_body_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
