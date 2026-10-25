import Validator.Showcase.LexerLeaf.Scanners.IdentFacts

/-!
[inferred] Checked preparation follows the frozen short-circuit paths, including
hyphen lookahead. Each call equation is justified by `at_read_exec_sound`.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — total identifier lookahead.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def identAdmit (a : EntryInput) (m : Mem) (cursor limit : Nat) : Bool :=
  decide (cursor < limit) && (wordByte (byteAt a m cursor) ||
    (byteAt a m cursor == 45 && letterByte (byteAt a m (cursor+1))))

macro "ident_prep_finish" : tactic => `(tactic| (
  refine ⟨_,(by
    change execControl _ _ _ _ _ identPrepCode = _
    repeat' first
    | control_step
    | control_call_step
    | solve | simp (disch := omega) [*,identEnv,identAtom,atReadAtom,controlReadAtom,
        Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,sourceLengths,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,u8,byteFetch,byteAt,bits_beq,
        unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,Nat.mod_eq_of_lt,
        BitVec.toNat_eq,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;>
        (first | rfl | omega | constructor <;> rfl)),?_,?_⟩
  · simp [*,identAdmit,wordByte,letterByte,digitByte,byteAt,identEnv,Symbolic.read,List.find?,Option.toExcept,u64,u8]
  · simp [identEnv,Symbolic.read,List.find?,Option.toExcept,u64]))

 theorem ident_prep (a : EntryInput) (m : Mem) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ∃ env, identExec a m (identEnv start limit cursor) identPrepCode = .ok (env,.normal) ∧
      Symbolic.read env "$shortCircuitResult4" = .ok (.bool (identAdmit a m cursor limit)) ∧
      Symbolic.read env "i@857" = .ok (u64 cursor) := by
  classical
  have hindex : cursor < a.n+64 := by omega
  have hnext : cursor+1 < a.n+64 := by omega
  have hadd : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) := (BitVec.ofNat_add cursor 1).symm
  have hsafe := safe_size_add cursor 1 (by omega)
  by_cases hgap : cursor < limit
  · by_cases hy : (m (a.source+BitVec.ofNat 64 cursor)).toNat = 45
    · by_cases n0 : 65 ≤ (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat <;> (try omega) <;>
        by_cases n1 : (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat ≤ 90 <;> (try omega) <;>
        by_cases n2 : 97 ≤ (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat <;> (try omega) <;>
        by_cases n3 : (m (a.source+BitVec.ofNat 64 (cursor+1))).toNat ≤ 122 <;> (try omega)
      all_goals ident_prep_finish
    · by_cases h0 : 65 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
        by_cases h1 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 90 <;> (try omega) <;>
        by_cases h2 : 97 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
        by_cases h3 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 122 <;> (try omega) <;>
        by_cases h4 : 48 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
        by_cases h5 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 57 <;> (try omega) <;>
        by_cases hu : (m (a.source+BitVec.ofNat 64 cursor)).toNat = 95 <;> (try omega)
      all_goals ident_prep_finish
  · ident_prep_finish

#print axioms ident_prep
end Validator.Showcase.FragmentV1.Lexer.Scanners
