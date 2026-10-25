import Validator.Showcase.FragmentV1Rules.Conversions
import Validator.Showcase.FragmentV1Rules.Arithmetic32
import Validator.Showcase.LexerCore.RootSnapshot.Accounting

/-! [inferred] The frozen last-token newline column stays within the packed range.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no guard is erased from the packed-column update.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem unsigned_shr8 (v : BitVec 32) :
    evalBinary .shr .unsigned (.bits .w32 v) (.bits .w64 (BitVec.ofNat 64 8)) = .ok (.bits .w32 (v >>> 8)) := by
  simp [evalBinary,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Width.bits,Pure.pure,Except.pure,
    instBEqSignedness.beq,Signedness.ctorIdx] <;> rfl

theorem safe_shr8 (v : BitVec 32) :
    safeResult .shr .unsigned (.bits .w32 v) (.bits .w64 (BitVec.ofNat 64 8)) 0 4294967295 = .ok true := by
  have bound := v.isLt
  simp [safeResult,Value.asInt,integer,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx,
    instBEqBinOp.beq,BinOp.ctorIdx,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asNat,
    Width.bits,show (BinOp.shr == BinOp.shl) = false from rfl]
  omega

theorem shr8_ofNat32 (packed : Nat) (bound : packed < 2^32) :
    BitVec.ofNat 32 packed >>> 8 = BitVec.ofNat 32 (packed/256) := by
  apply BitVec.eq_of_toNat_eq
  simp only [BitVec.toNat_ushiftRight,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,Nat.shiftRight_eq_div_pow]
  omega

def newlineColumn (token : Token) : Nat := token.colKind.toNat/256 + token.finish.toNat-token.start.toNat
def recoveredToken (token : Token) : Token :=
  ⟨token.finish,token.finish,token.line,BitVec.ofNat 32 (256*newlineColumn token) ||| BitVec.ofNat 32 6⟩

theorem newline_column_bounds (valid : TokenValid a token) :
    1 ≤ newlineColumn token ∧ newlineColumn token ≤ a.n+1 ∧
    token.colKind.toNat/256+token.finish.toNat ≤ 2*a.n+1 := by
  rcases valid with ⟨ordered,finish,line,kind,column,extent⟩
  unfold newlineColumn
  omega

theorem recovered_token_valid (hn : a.n ≤ 16777214) (valid : TokenValid a token) : TokenValid a (recoveredToken token) := by
  have bounds := newline_column_bounds valid
  have packed := packed32_toNat (newlineColumn token) 6 (by omega) (by omega)
  rcases valid with ⟨ordered,finish,line,kind,column,extent⟩
  simp only [TokenValid,recoveredToken,packed,Nat.sub_self,Nat.add_zero]
  exact ⟨by omega,finish,line,by omega,by omega,by omega⟩

#print axioms recovered_token_valid
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
