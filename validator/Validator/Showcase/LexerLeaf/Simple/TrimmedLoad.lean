import Validator.Showcase.LexerLeaf.Simple.TrimmedParts

/-!+[inferred] The first trailing-byte read is guarded by the positive loop test.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — guarded backward source read.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem trimmed_load (a : EntryInput) (mem : Mem) (begin finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hbegin : begin < cursor) (hfinish : cursor ≤ finish) (hlimit : finish ≤ a.n) :
    ∃ env, trimmedExec a mem (trimmedEnv begin finish cursor) trimmedSegments.1 = .ok (env,.normal) ∧
      Symbolic.read env "$loadField6" = .ok (.bits .w8 (mem (a.source+BitVec.ofNat 64 (cursor-1)))) ∧
      Symbolic.read env "end@5014" = .ok (u64 cursor) := by
  have hsub := ofNat64_sub cursor 1 (by omega) (by omega)
  have hsafe := safe_size_sub cursor 1 (by omega) (by omega)
  have hindex : cursor-1 < a.n+64 := by omega
  simp (disch := omega) [trimmedExec,trimmed_atom_load,trimmedEnv,trimmed_load_code,trimmedLoadCode,
    execControl,Symbolic.eval,Symbolic.read,List.find?,
    sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,
    Except.pure,Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,show (Width.w8 == Width.w8) = true from rfl,instBEqWidth.beq,Width.ctorIdx,Width.bits,u64,byteFetch,
    unsigned_lt,unsigned_sub,hsub,hsafe,Nat.mod_eq_of_lt,hindex]

end Validator.Showcase.FragmentV1.Lexer.Simple
