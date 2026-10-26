import S4Shape.V2.IdentFetch
import S4Shape.V2.IdentCode
import Validator.Showcase.FragmentV1Rules.CallEval

-- @ref LLP 0002.003#118-s4-the-route — exact accept/increment versus rejection/break behavior of the range body.
namespace S4Shape.V2.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option linter.unusedSimpArgs false

def rangeProtected : List Name := ["start@811","limit@824"]
def rangeEnv (start limit cursor : Nat) : Symbolic.Env :=
  [("i@857",u64 cursor),("start@811",u64 start),("limit@824",u64 limit)]

noncomputable def rangeExec (a : EntryInput) (m : Mem) (env : Symbolic.Env) (stmt : Stmt) :=
  execControl (rangeReadAtom identLocals rangeProtected a m "i@857" "$shapeNext" {} (shapeFetch a m))
    identLocals rangeProtected (sourceLengths a) env stmt

theorem word_hyphen : wordByte 45 = false := by decide

macro "range_body_finish" : tactic => `(tactic| (
  refine ⟨_,(by
    change execControl _ _ _ _ _ identBody = _
    simp only [identBody,letterExpr,wordExpr,block,List.foldr,Rewrite.eq,Rewrite.bin,Rewrite.bits]
    repeat' first
    | control_step
    | control_call_step
    | solve | simp (disch := omega) [*,identAdmit,rangeEnv,rangeProtected,identLocals,addedLocals,
        rangeReadAtom,controlReadAtom,shapeFetch,letterExpr,wordExpr,letterByte,wordByte,digitByte,Symbolic.eval,Symbolic.evalList,
        Symbolic.read,List.find?,sourceLengths,Value.asBool,Value.asNat,Value.asInt,integer,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,
        show (Signedness.unsigned == Signedness.signed) = false from rfl,
        Width.bits,u64,u8,byteFetch,byteAt,bits_beq,unsigned_eq,unsigned_add,unsigned_le,
        BitVec.toNat_eq,Nat.mod_eq_of_lt,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;>
        (first | rfl | omega | constructor <;> rfl)),?_⟩
  simp [*,identAdmit,wordByte,letterByte,digitByte,byteAt,word_hyphen,rangeEnv,rangeProtected,Symbolic.read,List.find?,Option.toExcept,u64,u8]))

theorem range_body_exec (a : EntryInput) (m : Mem) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (gap : cursor < limit) (bound : limit ≤ a.n) :
    ∃ env, rangeExec a m (rangeEnv start limit cursor) identBody =
        .ok (env,if identAdmit a m cursor limit then .normal else .breakLoop) ∧
      Symbolic.read env "i@857" =
        .ok (u64 (if identAdmit a m cursor limit then cursor+1 else cursor)) := by
  classical
  have hcursor : cursor < 2^64 := by omega
  have hnext : cursor+1 < 2^64 := by omega
  have hindex : cursor < a.n+64 := by omega
  have hlook : cursor+1 < a.n+64 := by omega
  have b0 : (m (a.source + BitVec.ofNat 64 cursor)).toNat < 256 := (m _).isLt
  have b1 : (m (a.source + BitVec.ofNat 64 (cursor+1))).toNat < 256 := (m _).isLt
  have b064 : (m (a.source + BitVec.ofNat 64 cursor)).toNat < 2^64 := by omega
  have b164 : (m (a.source + BitVec.ofNat 64 (cursor+1))).toNat < 2^64 := by omega
  have hadd : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) :=
    (BitVec.ofNat_add cursor 1).symm
  have hnextIndex : nextIndex (BitVec.ofNat 64 cursor) = cursor+1 := by
    simp [nextIndex,BitVec.toNat_add,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hnext]
  by_cases hyphen : (m (a.source+BitVec.ofNat 64 cursor)).toNat = 45
  · by_cases n0 : 65 ≤ (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat <;> (try omega) <;>
      by_cases n1 : (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat ≤ 90 <;> (try omega) <;>
      by_cases n2 : 97 ≤ (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat <;> (try omega) <;>
      by_cases n3 : (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat ≤ 122 <;> (try omega)
    all_goals range_body_finish
  · by_cases h0 : 65 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
      by_cases h1 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 90 <;> (try omega) <;>
      by_cases h2 : 97 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
      by_cases h3 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 122 <;> (try omega) <;>
      by_cases h4 : 48 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
      by_cases h5 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 57 <;> (try omega) <;>
      by_cases hu : (m (a.source+BitVec.ofNat 64 cursor)).toNat = 95 <;> (try omega)
    all_goals range_body_finish

#print axioms range_body_exec
end S4Shape.V2.IdentProof
