import S4Shape.V2.ScanJoint.SitesEmitFrozen
import SInline.EmitModel

-- @ref LLP 0002.003#118-s4-the-route — extract the frozen call's exact byte model from its existing ordered store trace.
namespace SInline.ScanFrozenEmitModel
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem bytes (a : EntryInput) (before after : Config) (s : LexState) (kind begin finish col available : Nat)
    (tokens : Tokens a before) (bounds : EmitBounds a s kind begin finish col available)
    (trace : S4Shape.V2.ScanMemory.Trace before.state after.state
      (S4Shape.V2.ScanMemory.emitWrites a s kind begin finish col)) :
    after.state.mem = (flatModel a before.state s kind begin finish col).mem ∧
    after.state.initialized = (flatModel a before.state s kind begin finish col).initialized := by
  have nowrap : a.tokens.toNat + a.tokenCapacity*16 ≤ 2^64 := Simple.token_nowrap tokens
  have inside : s.nref = 0 → s.ntok < a.tokenCapacity := by
    intro zero
    rcases bounds with ⟨_,_,_,credit,_,_,_,_,_,space⟩
    have := space zero
    have := credit.1
    have := credit.2
    omega
  have model := S4Shape.V2.ScanMemory.flat_model_trace (before := before.state)
    (kind := kind) (begin := begin) (finish := finish) (col := col) nowrap inside
  constructor
  · funext addr
    exact (S4Shape.V2.ScanMemory.traces_agree (x := addr) trace model rfl rfl).1
  · funext addr
    exact (S4Shape.V2.ScanMemory.traces_agree (x := addr) trace model rfl rfl).2

#print axioms bytes
end SInline.ScanFrozenEmitModel
