import SPromote.Links
import SPromote.ScalarMachine

/-!
[inferred] Origin facts describe actual source and target code pointers using
different value interpretations. The same checked graph transports both; loads
and stores use the actual eight-byte machine semantics, including undefined
cells that carry no origin fact yet.
-- @ref LLP 0002.003#118-s4-the-route — give the checked LR-origin facts an executable meaning.
-/
namespace SPromote.LinksSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement Links
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def Describes (values : Nat → Addr) (known : Nat → Option Nat) (store : Nat → Addr) : Prop :=
  ∀ location tag, known location = some tag → store location = values tag

theorem write_describes (values : Nat → Addr) (known : Nat → Option Nat) (store : Nat → Addr)
    (destination tag : Nat) (word : Addr) (same : word = values tag)
    (related : Describes values known store) :
    Describes values (fun q => if q = destination then some tag else known q)
      (write store destination word) := by
  intro location origin found
  by_cases equal : location = destination
  · subst location
    have sameTag : tag = origin := Option.some.inj (by simpa using found)
    simpa [sameTag] using same
  · have old : known location = some origin := by simpa only [equal,↓reduceIte] using found
    rw [write_other _ _ _ _ equal]
    exact related location origin old

theorem copy_describes (values : Nat → Addr) (known : Nat → Option Nat) (store : Nat → Addr)
    (destination input : Nat) (related : Describes values known store) :
    Describes values (fun q => if q = destination then known input else known q)
      (copy destination input store) := by
  intro location origin found
  by_cases equal : location = destination
  · subst location
    have old : known input = some origin := by simpa using found
    simpa only [copy,write_same] using related input origin old
  · have old : known location = some origin := by simpa only [equal,↓reduceIte] using found
    rw [copy,write_other _ _ _ _ equal]
    exact related location origin old

theorem call_view (base : Addr) (state : Arm64.State) (offset : Addr) :
    Links.view base (Arm64.exec (.branch true offset) state) =
      write (Links.view base state) 30 (state.pc+4) := by
  change WordView.view 3238 base {state.writeX 30 (state.pc+4) with pc := state.pc+offset} = _
  rw [WordView.pc,show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,WordView.write_register]
  rfl

theorem call_after (values : Nat → Addr) (base : Addr) (facts : Facts)
    (row : Context.Row) (state : Arm64.State) (offset : Addr)
    (related : Holds values base facts state)
    (pointer : state.pc+4 = values (row.index+1)) :
    ∀ location tag, after facts row (.branch true offset) location = some tag →
      Links.view base (Arm64.exec (.branch true offset) state) location = values tag := by
  rw [call_view]
  exact write_describes values (fun q => Abstract.lookup q facts.known) _ 30 (row.index+1) _ pointer related

theorem source_call_pointer (base host : Addr) (state : Arm64.State) (index : Nat)
    (atPC : state.pc = base+BitVec.ofNat 64 (4*index)) :
    state.pc+4 = sourceValue base host (index+1) := by
  simp only [sourceValue,show index+1 ≠ 0 by omega,↓reduceIte,atPC,
    Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem target_call_pointer (base host : Addr) (state : Arm64.State) (index : Nat)
    (atPC : state.pc = base+BitVec.ofNat 64 (4*(Target.point index+(Target.callAt index).length))) :
    state.pc+4 = targetValue base host (index+1) := by
  simp only [targetValue,show index+1 ≠ 0 by omega,↓reduceIte,Nat.add_sub_cancel,
    Target.returnLanding,atPC,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem load_after (values : Nat → Addr) (base : Addr) (facts : Facts)
    (row : Context.Row) (state : Arm64.State) (index : Fin 3238)
    (related : Holds values base facts state) (frameBase : state.x 6 = base) :
    ∀ location tag, after facts row (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*index.val)))) location = some tag →
      Links.view base (Arm64.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*index.val)))) state) location = values tag := by
  have bound : 8*index.val < 2^64 := by have := index.isLt; omega
  have copied := copy_describes values (fun q => Abstract.lookup q facts.known) (Links.view base state)
    30 (ScalarMachine.slotName index) related
  dsimp only [ScalarMachine.slotName,Links.view] at copied
  have viewEq := ScalarMachine.load_view base state (30 : Fin 31) index frameBase
  change ∀ location tag, _ → WordView.view 3238 base _ location = _
  rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,viewEq]
  intro location tag known
  have origin := copied location tag (by
    simpa [after,ScalarMachine.slotName,show (Recipe.reg (30 : Fin 31)) = (30 : Arm64.Reg) from rfl,
      BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,ScalarMachine.slotName] using known)
  simpa [Placement.copy,Placement.write,ScalarMachine.slotName,Links.view,show (30 : Fin 31).val = 30 from rfl] using origin

theorem store_after (values : Nat → Addr) (base : Addr) (facts : Facts)
    (row : Context.Row) (state : Arm64.State) (index : Fin 3238)
    (related : Holds values base facts state) (frameBase : state.x 6 = base)
    (nowrap : base.toNat+8*3238 ≤ 2^64) :
    ∀ location tag, after facts row (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*index.val)))) location = some tag →
      Links.view base (Arm64.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*index.val)))) state) location = values tag := by
  have bound : 8*index.val < 2^64 := by have := index.isLt; omega
  have copied := copy_describes values (fun q => Abstract.lookup q facts.known) (Links.view base state)
    (ScalarMachine.slotName index) 30 related
  dsimp only [ScalarMachine.slotName,Links.view] at copied
  have viewEq := ScalarMachine.store_view base state (30 : Fin 31) index frameBase nowrap
  change ∀ location tag, _ → WordView.view 3238 base _ location = _
  rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,viewEq]
  intro location tag known
  have origin := copied location tag (by
    simpa [after,ScalarMachine.slotName,show (Recipe.reg (30 : Fin 31)) = (30 : Arm64.Reg) from rfl,
      BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,ScalarMachine.slotName] using known)
  simpa [Placement.copy,Placement.write,ScalarMachine.slotName,Links.view,show (30 : Fin 31).val = 30 from rfl] using origin

#print axioms call_after
#print axioms load_after
#print axioms store_after
end SPromote.LinksSound
