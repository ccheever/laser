import SPromote.ScalarMachine

/-!
[inferred] Unchanged public accesses require a proved footprint, independently
of liveness and machine DataSafe. A public store preserves every private word;
an unchanged scalar load is a physical-register write with a demanded result.
-- @ref LLP 0002.003#118-s4-the-route — discharge actual memory framing rather than assuming private cells cannot escape.
-/
namespace SPromote.MemoryMachine
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement

def OutsideArena (base : Addr) (words : Nat) (address : Addr) (bytes : Nat) : Prop :=
  ∀ offset, offset < 8*words → ∀ byte, byte < bytes →
    base+BitVec.ofNat 64 offset ≠ address+BitVec.ofNat 64 byte

theorem read_after_public_write (base : Addr) (words : Nat) (memory : Mem)
    (address : Addr) (bytes : Nat) (value : BitVec (8*bytes)) (index : Fin words)
    (outside : OutsideArena base words address bytes) :
    (memory.writeLE address bytes value).readLE (base+BitVec.ofNat 64 (8*index.val)) 8 =
      memory.readLE (base+BitVec.ofNat 64 (8*index.val)) 8 := by
  apply readLE_writeLE_frame
  intro i hi j hj
  have bound := index.isLt
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using outside (8*index.val+i) (by omega) j hj

theorem view_public_write (base : Addr) (words : Nat) (state : Arm64.State)
    (address : Addr) (bytes : Nat) (value : BitVec (8*bytes))
    (outside : OutsideArena base words address bytes) :
    WordView.view words base {state with mem := state.mem.writeLE address bytes value} =
      WordView.view words base state := by
  funext location
  by_cases physical : location < 31
  · simp [WordView.view,physical]
  · by_cases flags : location = 32
    · simp [WordView.view,physical,flags]
    · by_cases slot : 100000 ≤ location ∧ (location-100000)%8 = 0 ∧ (location-100000)/8 < words
      · let index : Fin words := ⟨(location-100000)/8,slot.2.2⟩
        have offset : location-100000 = 8*index.val := by dsimp [index]; omega
        simp only [WordView.view,physical,↓reduceDIte,flags,↓reduceIte,slot]
        rw [offset]
        exact read_after_public_write base words state.mem address bytes value index outside
      · simp [WordView.view,physical,flags,slot]

theorem scalar_load_view (frame : Addr) (words : Nat) (state : Arm64.State)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q) :
    WordView.view words frame (Arm64.exec
      (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) state) =
      write (WordView.view words frame state) destination.val
        ((state.mem.readLE (state.x base+offset) size.bytes).setWidth 64) := by
  rw [Recipe.load_offset _ _ _ _ _ scalar,WordView.pc,WordView.write_register]

theorem scalar_store_view (frame : Addr) (words : Nat) (state : Arm64.State)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (outside : OutsideArena frame words (state.x base+offset) size.bytes) :
    WordView.view words frame (Arm64.exec
      (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) state) =
      WordView.view words frame state := by
  rw [Recipe.store_offset _ _ _ _ _ scalar]
  change WordView.view words frame {state with mem :=
    (state.mem.writeLE (state.x base+offset) size.bytes ((state.x input).setWidth (8*size.bytes)))} = _
  exact view_public_write frame words state _ _ _ outside

theorem scalar_load_related (frame : Addr) (words : Nat) (source target : Arm64.State)
    (plan : Nat → Nat) (before after : List Nat) (size : Arm64.Size)
    (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (registerPlan : plan destination.val = destination.val)
    (related : Related plan before (WordView.view words frame source) (WordView.view words frame target))
    (carried : ∀ q ∈ after, q ≠ destination.val → q ∈ before)
    (safe : WriteSafe plan destination.val after)
    (read : destination.val ∈ after →
      source.mem.readLE (source.x base+offset) size.bytes = target.mem.readLE (target.x base+offset) size.bytes) :
    Related plan after
      (WordView.view words frame (Arm64.exec
        (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source))
      (WordView.view words frame (Arm64.exec
        (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target)) := by
  rw [scalar_load_view frame words source size destination base offset scalar,
    scalar_load_view frame words target size destination base offset scalar]
  have result := Transfer.write_demand plan before after
    (WordView.view words frame source) (WordView.view words frame target) destination.val
    ((source.mem.readLE (source.x base+offset) size.bytes).setWidth 64)
    ((target.mem.readLE (target.x base+offset) size.bytes).setWidth 64)
    related carried safe (fun demand => by rw [read demand])
  simpa only [registerPlan] using result

theorem scalar_store_related (frame : Addr) (words : Nat) (source target : Arm64.State)
    (plan : Nat → Nat) (before after : List Nat) (size : Arm64.Size)
    (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (outsideSource : OutsideArena frame words (source.x base+offset) size.bytes)
    (outsideTarget : OutsideArena frame words (target.x base+offset) size.bytes)
    (related : Related plan before (WordView.view words frame source) (WordView.view words frame target))
    (carried : ∀ q ∈ after, q ∈ before) :
    Related plan after
      (WordView.view words frame (Arm64.exec
        (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source))
      (WordView.view words frame (Arm64.exec
        (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target)) := by
  rw [scalar_store_view frame words source size input base offset scalar outsideSource,
    scalar_store_view frame words target size input base offset scalar outsideTarget]
  exact related_mono plan after before _ _ carried related

#print axioms view_public_write
#print axioms scalar_load_related
#print axioms scalar_store_related
end SPromote.MemoryMachine
