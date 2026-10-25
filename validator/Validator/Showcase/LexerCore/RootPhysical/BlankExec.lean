import Validator.Showcase.LexerCore.RootPhysical.RootRead
import Validator.Showcase.LexerCore.RootPhysical.ControlEval

/-!
[inferred] Blank/comment routing uses the root's exact short-circuit tree.
The lookahead value is supplied only by the checked at callback.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — classify the actual physical-line continuation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical.Blank
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def names : List Name := ["s@5117.ntok","s@5117.nref","s@5117.depth","s@5117.line",
  "s@5117.seen","s@5117.first","s@5117.second","count@5214","n@4773","tok_cap@4807",
  "consumed@5293","next@5638","end@5725","pos@5780","tab@5805"]

def flag (a : EntryInput) (m : Mem) (pos finish : Nat) : Bool :=
  decide (pos = finish) ||
    (m (a.source+BitVec.ofNat 64 pos) == 47#8 && m (a.source+BitVec.ofNat 64 (pos+1)) == 47#8)

def execute (a : EntryInput) (m : Mem) (known : Env) (stmt : Stmt) : EvalM (Env × Flow) :=
  execControl (rootAtom a m names) LaserFragment.fn_935.locals names (Scan.sourceLengths a) known stmt

private theorem size_eq (i j : Nat) (hi : i < 2^64) (hj : j < 2^64) :
    evalBinary .eq .unsigned (.bits .w64 (BitVec.ofNat 64 i)) (.bits .w64 (BitVec.ofNat 64 j)) =
      .ok (.bool (decide (i = j))) := by
  simp [unsigned_eq,bits_beq,Nat.mod_eq_of_lt hi,Nat.mod_eq_of_lt hj]

macro "blank_certificate" : tactic => `(tactic| (
  simp [flag, *]
  refine ⟨?_,?_,?_⟩
  rotate_left
  · unfold execute
    repeat first
      | root_control_step
      | solve
        | simp (disch := omega) [*, Symbolic.eval,Symbolic.read_cons,rootAtom,atAtom,controlReadAtom,names,
            decl51,decl52,decl53,decl54,decl55,decl56,decl57,decl58,decl59,decl60,decl61,decl62,
            decl63,decl64,decl65,decl66,decl67,decl68,
            byteFetch,Scan.sourceLengths,u64,u8,size_eq,unsigned_eq .w8,unsigned_lt,size_add_one,
            safe_size_add,byteAt,BitVec.ofNat_toNat,BitVec.setWidth_eq,
            Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
            Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq] <;> first | rfl | exact ⟨rfl,rfl⟩
  · simp [Symbolic.read_cons,u64, *]))

 theorem branch_exec (a : EntryInput) (m : Mem) (known : Env) (base pos finish next : Nat)
    (hn : a.n ≤ 16777214) (ordered : pos ≤ finish) (bound : finish ≤ a.n)
    (rp : Symbolic.read known "pos@5780" = .ok (u64 pos))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rn : Symbolic.read known "next@5638" = .ok (u64 next))
    (rb : Symbolic.read known "s@5117.base" = .ok (u64 base)) :
    ∃ after, execute a m known blankBranch =
        .ok (after,if flag a m pos finish then .continueLoop else .normal) ∧
      Symbolic.read after "s@5117.base" = .ok (u64 (if flag a m pos finish then next else base)) := by
  have loadBound : pos < a.n+64 := by omega
  have lookBound : pos+1 < a.n+64 := by omega
  by_cases empty : pos = finish
  · blank_certificate
  · by_cases slash : m (a.source+BitVec.ofNat 64 pos) = 47#8
    · by_cases slashNext : m (a.source+BitVec.ofNat 64 (pos+1)) = 47#8
      · blank_certificate
      · blank_certificate
    · blank_certificate

end Validator.Showcase.FragmentV1.Lexer.RootPhysical.Blank
