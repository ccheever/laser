import Validator.Showcase.LexerLeaf.Simple.TrimmedParts
import Validator.Showcase.FragmentV1Rules.ControlEval

/-!
[inferred] The guarded two-byte branch removes two bytes or preserves the cursor.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded backward cursor.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option linter.unusedSimpArgs false

theorem trimmed_two (a : EntryInput) (mem : Mem) (begin finish cursor : Nat) (byte : BitVec 8)
    (hn : a.n ≤ 16777214) (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ env flow, trimmedExec a mem (("c@5140",.bits .w8 byte)::trimmedEnv begin finish cursor)
      trimmedSegments.2.2.1 = .ok (env,flow) ∧
      Symbolic.read env "c@5140" = .ok (.bits .w8 byte) ∧ TrimmedChoice begin cursor env flow := by
  have hadd : BitVec.ofNat 64 begin+BitVec.ofNat 64 2 = BitVec.ofNat 64 (begin+2) :=
    (BitVec.ofNat_add begin 2).symm
  have hsafeadd := safe_size_add begin 2 (by omega)
  by_cases hgap : begin+2 ≤ cursor
  · have hsub := ofNat64_sub cursor 2 (by omega) (by omega)
    have hsafe := safe_size_sub cursor 2 (by omega) (by omega)
    have hindex : cursor-2 < a.n+64 := by omega
    by_cases hd : (mem (a.source+BitVec.ofNat 64 (cursor-2))).toNat = 194 <;> (try omega) <;>
      by_cases h0 : byte.toNat = 133 <;> (try omega) <;>
      by_cases h1 : byte.toNat = 160 <;> (try omega) <;>
    all_goals
      refine ⟨_,_,(by
        change execControl _ _ _ _ _ trimmedTwoCode = _
        repeat' first
        | control_step
        | solve | simp (disch := omega) [hgap,hd,h0,h1,hadd,hsafeadd,hsub,hsafe,hindex,
            trimmedEnv,trimmed_atom_load,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
            Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
            Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
            show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,
            bits_beq,unsigned_eq,unsigned_lt,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
            BitVec.toNat_eq] <;> (first | rfl | constructor <;> rfl)),?cRead,?post⟩
      case cRead => simp [trimmedEnv,Symbolic.read,List.find?,Option.toExcept]
      case post =>
        simp [trimmedEnv,TrimmedChoice,Symbolic.read,List.find?,Option.toExcept,u64] <;>
          exact ⟨cursor-2,by omega,by omega,rfl⟩
  · refine ⟨_,_,(by
      change execControl _ _ _ _ _ trimmedTwoCode = _
      repeat' first
      | control_step
      | solve | simp (disch := omega) [hgap,hadd,hsafeadd,
          trimmedEnv,trimmed_atom_load,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
          Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
          Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
          show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,
          bits_beq,unsigned_eq,unsigned_lt,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
          BitVec.toNat_eq] <;> (first | rfl | constructor <;> rfl)),?cRead,?post⟩
    case cRead => simp [trimmedEnv,Symbolic.read,List.find?,Option.toExcept]
    case post => simp [trimmedEnv,TrimmedChoice,Symbolic.read,List.find?,Option.toExcept,u64]

end Validator.Showcase.FragmentV1.Lexer.Simple
