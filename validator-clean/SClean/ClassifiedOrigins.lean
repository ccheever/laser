import SClean.JointOrigins
import SClean.InitialOrigins
import SPromote.OriginMemory

/-!
[inferred] Actual promoted access classification protects saved-link words
through an indirect store. Reuse the original protected-memory and origin
semantics after checking that the cleanup origin domain is identical. This
does not assume equality of dead private payload values.
-- @ref LLP 0002.003#34-producers — preserve relocated return origins through classified indirect accesses.
-/
namespace SClean.ClassifiedOrigins
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem link_offsets : Links.proposal.links = SPromote.Context.links := by
  have checked := LinkFacts00.initial
  simp only [Links.initialCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  exact checked.2

theorem names (facts : Links.Facts) (row : Demand.Row) (checked : Links.rowCheck facts row = true) :
    facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true := by
  simp only [Links.rowCheck,Bool.and_eq_true] at checked
  apply List.all_eq_true.mpr
  intro pair member
  have found := List.all_eq_true.mp checked.1.2 pair member
  simp only [Bool.and_eq_true] at found
  have allowed := found.1
  simpa only [Links.allowed,link_offsets,SPromote.OriginShape.allowed] using allowed

theorem store (sourceValues targetValues : Nat → Addr) (frame code : Addr) (facts : Links.Facts)
    (source target : Arm64.State) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nowrap : frame.toNat+25904 ≤ 2^64)
    (domain : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (classified : SPromote.AccessClass.Classified frame code SPromote.Context.proposal.taken
      ⟨false,source.x base+offset,size.bytes⟩)
    (address : source.x base = target.x base)
    (left : LinksSound.Holds sourceValues frame facts source)
    (right : LinksSound.Holds targetValues frame facts target) :
    LinksSound.Holds sourceValues frame facts (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source) ∧
    LinksSound.Holds targetValues frame facts (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target) := by
  have outside := SPromote.ProtectedMemory.classified frame code ⟨false,source.x base+offset,size.bytes⟩ nowrap classified
  have other : SPromote.Scope.Outside frame SPromote.Context.links (target.x base+offset) size.bytes := by
    rw [←address]
    exact outside
  exact ⟨SPromote.OriginMemory.store sourceValues frame facts source size input base offset scalar domain outside left,
    SPromote.OriginMemory.store targetValues frame facts target size input base offset scalar domain other right⟩

theorem load (sourceValues targetValues : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (source target : Arm64.State) (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (ordinary : destination.val ≠ 30)
    (domain : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (left : LinksSound.Holds sourceValues frame facts source)
    (right : LinksSound.Holds targetValues frame facts target) :
    LinksSound.Holds sourceValues frame facts (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source) ∧
    LinksSound.Holds targetValues frame facts (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target) :=
  ⟨SPromote.OriginMemory.load sourceValues frame facts source size destination base offset scalar ordinary domain left,
    SPromote.OriginMemory.load targetValues frame facts target size destination base offset scalar ordinary domain right⟩

theorem edge (sourceValues targetValues : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (row : Demand.Row) (source target : Arm64.State) (load : Bool) (size : Arm64.Size)
    (rt rn : Fin 31) (offset : Addr) (ordinary : rt.val ≠ 30)
    (checked : Links.edgeCheck facts row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = true)
    (left : LinksSound.Holds sourceValues frame facts source)
    (right : LinksSound.Holds targetValues frame facts target)
    (next : Nat × Nat) (member : next ∈ row.successors) :
    (Links.atRow next.1 next.2).reachable = true ∧
      LinksSound.Holds sourceValues frame (Links.atRow next.1 next.2) source ∧
      LinksSound.Holds targetValues frame (Links.atRow next.1 next.2) target := by
  apply JointOrigins.edge sourceValues targetValues frame facts row _ source target checked ?_ ?_ next member
  · intro q tag known
    rw [LinksSound.after,SPromote.OriginMemory.after facts (LinksSound.row row) load size rt rn offset ordinary] at known
    exact left q tag known
  · intro q tag known
    rw [LinksSound.after,SPromote.OriginMemory.after facts (LinksSound.row row) load size rt rn offset ordinary] at known
    exact right q tag known

#print axioms names
#print axioms store
#print axioms load
#print axioms edge
end SClean.ClassifiedOrigins
