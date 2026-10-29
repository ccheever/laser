import SClean.Split.Memory.Cleanup.PairFacts
import SClean.Split.Memory.ReplayForm

/-!
[inferred] Successful ordinary rows preserve the independently checked
saved-link origin domain. Discarded private payloads receive no equality
obligation.
-- @ref LLP 0002.003#34-producers — frame pointer origins through pure and unprotected private copies.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem private_ordinary (load : Bool) (register : Fin 31) (slot : Fin 3238)
    (checked : Links.ordinary (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) = true) :
    register.val ≠ 30 ∧ 8*slot.val ∉ Links.proposal.links := by
  have numeric : (BitVec.ofNat 64 (8*slot.val)).toNat = 8*slot.val := by
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by have := slot.isLt; omega)]
  simpa [Links.ordinary,Recipe.reg_toNat,numeric] using checked

theorem ordinary_holds (origin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (source : Arm64.State) (instruction : Instr) (values next : Nat → Term)
    (compiled : Symbolic.ordinary instruction values = some next)
    (ordinary : Links.ordinary instruction = true) (pure : PureForms.check instruction = true)
    (frameBase : source.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds origin frame facts source) :
    LinksSound.Holds origin frame facts (Arm64.exec instruction source) := by
  rcases ordinary_cases instruction values next compiled with ⟨operation,rfl⟩ | ⟨action,compiled⟩
  · cases operation with
    | store input slot =>
      have notLink := (private_ordinary false input slot ordinary).2
      apply SPromote.PrivateOrigins.copy origin frame facts source (.store input slot) frameBase nowrap names ?_ holds
      change SPromote.OriginShape.allowed (100000+8*slot.val) = false
      have sourceLinks := ClassifiedOrigins.link_offsets
      rw [sourceLinks] at notLink
      simp [SPromote.OriginShape.allowed,notLink,show 100000+8*slot.val ≠ 30 by omega]
    | load destination slot =>
      exact SPromote.PrivateOrigins.copy origin frame facts source (.load destination slot) frameBase nowrap names
        (SPromote.PrivateOrigins.physical_unprotected destination (private_ordinary true destination slot ordinary).1) holds
    | move destination input =>
      obtain ⟨action,compiled⟩ := Replay.pure_action (Recipe.move destination input) rfl
      exact scalar_origins origin frame facts source _ _ action compiled pure names holds
  · exact scalar_origins origin frame facts source instruction values action compiled pure names holds

theorem ordinary_after (facts : Links.Facts) (row : Demand.Row) (instruction : Instr)
    (values next : Nat → Term) (compiled : Symbolic.ordinary instruction values = some next)
    (ordinary : Links.ordinary instruction = true) (q : Nat) :
    Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known := by
  rw [LinksSound.after]
  rcases ordinary_cases instruction values next compiled with ⟨operation,rfl⟩ | ⟨action,compiled⟩
  · cases operation with
    | store input slot =>
      exact SPromote.PrivateOrigins.ordinary_after facts (LinksSound.row row) false input _
        (private_ordinary false input slot ordinary).1 q
    | load destination slot =>
      exact SPromote.PrivateOrigins.ordinary_after facts (LinksSound.row row) true destination _
        (private_ordinary true destination slot ordinary).1 q
    | move destination input => rfl
  · exact SPromote.OriginMachine.pure_after facts (LinksSound.row row) instruction
      (scalar_supported instruction values action compiled) q

#print axioms ordinary_holds
#print axioms ordinary_after
end SClean.Split.Memory.Cleanup
