import Validator.Showcase.LexerCore.RootSnapshot.CopyModel
import Validator.Showcase.LexerCore.RootSnapshot.TokenArithmetic
import Validator.Showcase.LexerLeaf.Simple.TokenPrefix
import Validator.Showcase.LexerCore.RootSnapshot.Scalar

/-! [inferred] The last-token newline reads one committed record and writes one new record.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — explicit initialized record update and output footprint.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

abbrev manualKeep : List Name := keep.filter (· != "s@5117.ntok")
def tokenFields (start finish line packed : Nat) : Token :=
  ⟨BitVec.ofNat 32 start,BitVec.ofNat 32 finish,BitVec.ofNat 32 line,BitVec.ofNat 32 packed⟩

def manualRead (a : EntryInput) (model : State) (i : Nat) : State :=
  let s := recordAccess model (Simple.tokenBuffer a) (Simple.tokenField "start" 0) (Simple.tokenAddress a i 0) false ⟨"lexer.lsr",232,20,[]⟩
  let s := recordAccess s (Simple.tokenBuffer a) (Simple.tokenField "end" 4) (Simple.tokenAddress a i 4) false ⟨"lexer.lsr",232,20,[]⟩
  let s := recordAccess s (Simple.tokenBuffer a) (Simple.tokenField "line" 8) (Simple.tokenAddress a i 8) false ⟨"lexer.lsr",232,20,[]⟩
  recordAccess s (Simple.tokenBuffer a) (Simple.tokenField "col_kind" 12) (Simple.tokenAddress a i 12) false ⟨"lexer.lsr",232,20,[]⟩
def manualModel (a : EntryInput) (model : State) (count : Nat) (last : Token) : State :=
  Simple.storeToken a (manualRead a model (count-1)) count (recoveredToken last)
    ⟨"lexer.lsr",233,9,[]⟩ ⟨"lexer.lsr",234,9,[]⟩ ⟨"lexer.lsr",235,9,[]⟩ ⟨"lexer.lsr",236,9,[]⟩

theorem manualModel_effect (tokens : Tokens a c) (model : State) (count : Nat)
    (inside : count < a.tokenCapacity) : ByteEffect (TokenRange a count 1) model (manualModel a model count last) := by
  exact (ByteEffect.read _ _ _ _ _ _).trans ((ByteEffect.read _ _ _ _ _ _).trans
    ((ByteEffect.read _ _ _ _ _ _).trans ((ByteEffect.read _ _ _ _ _ _).trans
      (Simple.storeToken_effect (Simple.token_nowrap tokens) inside))))

theorem manualModel_initialized (tokens : Tokens a c) (model : State) (count : Nat)
    (inside : count < a.tokenCapacity) (j : Nat) (hj : j < 16) :
    (manualModel a model count last).initialized (a.tokens+BitVec.ofNat 64 (16*count+j)) = true :=
  Simple.storeToken_initialized (Simple.token_nowrap tokens) inside j hj

theorem manualModel_read (tokens : Tokens a c) (model : State) (count : Nat) (inside : count < a.tokenCapacity) :
    readToken (manualModel a model count last).mem a.tokens count = recoveredToken last :=
  Simple.storeToken_read (Simple.token_nowrap tokens) inside

theorem token_field_reads (a : EntryInput) (model : State) (i : Nat) :
    (Simple.tokenField "start" 0).ty.read model.mem (Simple.tokenAddress a i 0) = .bits .w32 (readToken model.mem a.tokens i).start ∧
    (Simple.tokenField "end" 4).ty.read model.mem (Simple.tokenAddress a i 4) = .bits .w32 (readToken model.mem a.tokens i).finish ∧
    (Simple.tokenField "line" 8).ty.read model.mem (Simple.tokenAddress a i 8) = .bits .w32 (readToken model.mem a.tokens i).line ∧
    (Simple.tokenField "col_kind" 12).ty.read model.mem (Simple.tokenAddress a i 12) = .bits .w32 (readToken model.mem a.tokens i).colKind := by
  simp [Simple.tokenField,Ty.read,Width.bits,BitVec.setWidth_eq,readToken,
    Simple.token_address_offset a i 4,Simple.token_address_offset a i 8,
    Simple.token_address_offset a i 12,Simple.token_address_base]

#print axioms manualModel_effect
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
