import Validator.Showcase.LexerLeaf.Simple.TrimmedParts

/-!+[inferred] The ASCII branch either preserves the cursor or removes one byte.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded backward cursor.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem trimmed_ascii (a : EntryInput) (mem : Mem) (begin finish cursor : Nat) (byte : BitVec 8)
    (hn : a.n ≤ 16777214) (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ env flow, trimmedExec a mem (("$loadField6",.bits .w8 byte)::trimmedEnv begin finish cursor)
      trimmedSegments.2.1 = .ok (env,flow) ∧
      Symbolic.read env "c@5140" = .ok (.bits .w8 byte) ∧ TrimmedChoice begin cursor env flow := by
  have hsub := ofNat64_sub cursor 1 (by omega) (by omega)
  have hsafe := safe_size_sub cursor 1 (by omega) (by omega)
  by_cases h0 : byte.toNat = 32 <;> (try omega) <;>
    by_cases h1 : 9 ≤ byte.toNat <;> (try omega) <;>
    by_cases h2 : byte.toNat ≤ 13 <;> (try omega) <;>
    simp (disch := omega) [h0,h1,h2,trimmedExec,trimmed_atom_load,trimmedEnv,trimmed_ascii_code,trimmedAsciiCode,
      execControl,Symbolic.eval,Symbolic.read,List.find?,
      sourceLengths,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,
      Except.pure,Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,instBEqWidth.beq,Width.ctorIdx,Width.bits,u64,
      unsigned_eq,unsigned_le,unsigned_ge,unsigned_sub,hsub,hsafe,BitVec.toNat_eq,TrimmedChoice,and_assoc] <;>
    exact ⟨cursor-1,by omega,by omega,rfl⟩

end Validator.Showcase.FragmentV1.Lexer.Simple
