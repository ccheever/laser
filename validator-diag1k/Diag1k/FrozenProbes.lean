import Diag1k.FrozenForms
import Diag1k.Gather
import SDscan.Split.Quote.SourceCheckDefs

-- @ref LLP 0010.002#2-choices — compare one fixed-inventory theorem against per-image recomputation.
namespace Diag1k.FrozenProbes
open Validator Arm64 Layout Layout.Dscan.SliceG
open Diag1k.FrozenForms
open SDscan.Split
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def b43Decode : Prop := (List.range 74).all (fun k =>
  ((pinnedRead (281+k)).bind decodeFrozen).isSome &&
  ((newRead (2424+k)).bind decodeFrozen).isSome) = true
def b43Decode_dec : Decidable b43Decode := by unfold b43Decode; infer_instance

def b906Decode : Prop := (List.range 1).all (fun k =>
  ((pinnedRead (4254+k)).bind decodeFrozen).isSome &&
  ((newRead (297+k)).bind decodeFrozen).isSome) = true
def b906Decode_dec : Decidable b906Decode := by unfold b906Decode; infer_instance

def deadCheck (i : Nat) : Bool :=
  let e := Quote.Dead.effects (Quote.Dead.code i)
  decide (decodeFrozen (SDscan.WordTransport.wordAt 2 i) = some (Quote.Dead.code i)) &&
  decide (e.1 &&& (127-Quote.Dead.live i) = 0) &&
  (Quote.Dead.next i).all (fun j => decide (j < 4359 ∧
    Quote.Dead.live j &&& (127-e.2) &&& (127-Quote.Dead.live i) = 0))

theorem deadCheck_eq (i : Nat) : deadCheck i = Quote.Dead.check i := by
  simp only [deadCheck, Quote.Dead.check, decodeFrozen_eq]

def deadLast : Prop := ∀ j : Fin 34,
  (List.range (min 64 (4359-64*(35+j.val)))).all (fun k => deadCheck (64*(35+j.val)+k)) = true
def deadLast_dec : Decidable deadLast := by unfold deadLast; infer_instance

def sourceCheck (j : Nat) : Bool := (List.range (min 64 (4359-64*j))).all fun k =>
  let i := 64*j+k
  decide (decodeFrozen (SDscan.WordTransport.wordAt 2 i) = some (Quote.Dead.code i)) &&
  Quote.reservedCheck (Quote.Dead.code i)

def source7 : Prop := ∀ j : Fin 8, sourceCheck (56+j.val) = true
def source7_dec : Decidable source7 := by unfold source7; infer_instance

def demand52Decode : Prop := (List.range 64).all (fun k =>
  decide (Line.codeAt (3328+k) = decodeFrozen (SDscan.WordTransport.wordAt 3 (3328+k)))) = true
def demand52Decode_dec : Decidable demand52Decode := by unfold demand52Decode; infer_instance

def deadChunk60 : Prop := (List.range 64).all (fun k => deadCheck (3840+k)) = true
def deadChunk60_dec : Decidable deadChunk60 := by unfold deadChunk60; infer_instance

end Diag1k.FrozenProbes
