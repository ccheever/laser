import Validator.Showcase.LexerLeaf.Simple.TrimmedParts
import Validator.Showcase.FragmentV1Rules.ControlEval

/-!
[inferred] The guarded three-byte branch removes three bytes or preserves the cursor.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded backward cursor.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000
set_option linter.unusedSimpArgs false

theorem trimmed_three (a : EntryInput) (mem : Mem) (begin finish cursor : Nat) (byte : BitVec 8)
    (hn : a.n ≤ 16777214) (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ env flow, trimmedExec a mem (("c@5140",.bits .w8 byte)::trimmedEnv begin finish cursor)
      trimmedSegments.2.2.2 = .ok (env,flow) ∧
      Symbolic.read env "c@5140" = .ok (.bits .w8 byte) ∧ TrimmedChoice begin cursor env flow := by
  have hadd : BitVec.ofNat 64 begin+BitVec.ofNat 64 3 = BitVec.ofNat 64 (begin+3) :=
    (BitVec.ofNat_add begin 3).symm
  have hsafeadd := safe_size_add begin 3 (by omega)
  by_cases hgap : begin+3 ≤ cursor
  · have hsub := ofNat64_sub cursor 3 (by omega) (by omega)
    have hsafe := safe_size_sub cursor 3 (by omega) (by omega)
    have hsub2 := ofNat64_sub cursor 2 (by omega) (by omega)
    have hsafe2 := safe_size_sub cursor 2 (by omega) (by omega)
    have hindex : cursor-3 < a.n+64 := by omega
    have hindex2 : cursor-2 < a.n+64 := by omega
    by_cases ha : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 225
    all_goals first
      | guard_hyp ha : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 225
        by_cases hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 154 <;>
          by_cases hc : byte.toNat = 128 <;> (try omega)
      | by_cases hb : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 226
        all_goals first
          | guard_hyp hb : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 226
            by_cases hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 128
            all_goals first
              | guard_hyp hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 128
                by_cases hlo : 128 ≤ byte.toNat <;> (try omega) <;>
                  by_cases hhi : byte.toNat ≤ 138 <;> (try omega) <;>
                  by_cases hc0 : byte.toNat = 168 <;> (try omega) <;>
                  by_cases hc1 : byte.toNat = 169 <;> (try omega) <;>
                  by_cases hc2 : byte.toNat = 175 <;> (try omega)
              | by_cases he : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 129 <;>
                  by_cases hc : byte.toNat = 159 <;> (try omega)
          | by_cases hz : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 227
            all_goals first
              | guard_hyp hz : (mem (a.source+BitVec.ofNat 64 (cursor-3))).toNat = 227
                by_cases hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 128 <;>
                  by_cases hc : byte.toNat = 128 <;> (try omega)
              | skip
    all_goals
      refine ⟨_,_,(by
        change execControl _ _ _ _ _ trimmedThreeCode = _
        repeat' first
        | control_step
        | solve | simp (disch := omega) [*,
            trimmedEnv,trimmed_atom_load,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
            Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
            Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
            show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,
            bits_beq,unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
            BitVec.toNat_eq] <;> (first | rfl | constructor <;> rfl)),?cRead,?post⟩
      case cRead => simp [trimmedEnv,Symbolic.read,List.find?,Option.toExcept]
      case post =>
        simp [trimmedEnv,TrimmedChoice,Symbolic.read,List.find?,Option.toExcept,u64] <;>
          exact ⟨cursor-3,by omega,by omega,rfl⟩
  · refine ⟨_,_,(by
      change execControl _ _ _ _ _ trimmedThreeCode = _
      repeat' first
      | control_step
      | solve | simp (disch := omega) [*,
          trimmedEnv,trimmed_atom_load,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
          Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
          Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
          show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,
          bits_beq,unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
          BitVec.toNat_eq] <;> (first | rfl | constructor <;> rfl)),?cRead,?post⟩
    case cRead => simp [trimmedEnv,Symbolic.read,List.find?,Option.toExcept]
    case post => simp [trimmedEnv,TrimmedChoice,Symbolic.read,List.find?,Option.toExcept,u64]

end Validator.Showcase.FragmentV1.Lexer.Simple
