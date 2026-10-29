import SClean.Split.Safety.CleanupOriginEdges

/-!
[inferred] Pool ADR writes a data register outside the saved-link domain.
Its separately relocated numerical payload therefore preserves return tags.
-- @ref LLP 0002.003#34-producers — frame saved-link provenance through actual PC-derived pool addresses.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

theorem cleanup_write_origin_frame (origin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (source : Arm64.State) (destination : Fin 31) (word : Addr) (nonlink : destination.val ≠ 30)
    (domain : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds origin frame facts source) :
    LinksSound.Holds origin frame facts (source.writeX (Recipe.reg destination) word) := by
  unfold LinksSound.Holds SPromote.Links.Holds SPromote.Links.view at holds ⊢
  rw [SPromote.WordView.write_register]
  exact SPromote.OriginMachine.write_preserves origin (fun q => SPromote.Abstract.lookup q facts.known) _ destination.val word
    (SPromote.OriginMachine.unprotected_absent facts domain destination.val (SPromote.PrivateOrigins.physical_unprotected destination nonlink)) holds

theorem cleanup_adr_origin_frame (origin : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (source : Arm64.State) (destination : Fin 31) (offset : Addr) (nonlink : destination.val ≠ 30)
    (domain : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : LinksSound.Holds origin frame facts source) :
    LinksSound.Holds origin frame facts (Arm64.exec (.adr false (Recipe.reg destination) offset) source) := by
  have written := cleanup_write_origin_frame origin frame facts source destination (source.pc+offset) nonlink domain holds
  intro q tag known
  change SPromote.WordView.view 3238 frame {source.writeX (Recipe.reg destination) (source.pc+offset) with pc := source.pc+4} q = _
  rw [SPromote.WordView.pc]
  exact written q tag known

theorem adr_lookup_after (facts : Links.Facts) (row : Demand.Row) (destination : Arm64.Reg) (offset : Addr) (q : Nat) :
    Links.after facts row (.adr false destination offset) q = SPromote.Abstract.lookup q facts.known := rfl

end SClean.Split.Safety
