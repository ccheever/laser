import Layout.ImageMemory
import Layout.FrameGuards
import Layout.FrameRegister
import Validator.Lower.FragmentV1.Safety

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] recover evolving old-image placement from the existing all-prefix safety witness instead of assuming fresh placement at every step.
namespace Layout.SafetyFrames
open Validator Arm64
open Showcase.FragmentV1
open FragmentV1Machine
open Lower.FragmentV1

theorem dataSafe_tail (a : EntryInput) (fuel : Nat) (s : FragmentV1Machine.State) (i : Instr)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i)
    (safe : DataSafe a (fuel+1) s) : DataSafe a fuel (Word.exec i s) := by
  refine ⟨safe.1,?_⟩
  intro k hk t ran instruction fetched event member
  apply safe.2 (k+1) (by omega) t ?_ instruction fetched event member
  simpa [FragmentV1Machine.run,Word.step_eq s i decoded] using ran

theorem dataSafe_run_immutable (a : EntryInput) (fuel : Nat) (s t : FragmentV1Machine.State)
    (compatible : Word.CompatibleRegions s) (safe : DataSafe a fuel s)
    (ran : FragmentV1Machine.run fuel s = some t) : Immutable s t := by
  induction fuel generalizing s with
  | zero =>
    have eq : s = t := Option.some.inj ran
    subst t
    intro r member readonly addr inside
    rfl
  | succ fuel ih =>
    cases decoded : decode (s.machine.mem.readLE s.machine.pc 4) with
    | none => simp [FragmentV1Machine.run,FragmentV1Machine.step,Arm64.step,decoded] at ran
    | some i =>
      have tail : FragmentV1Machine.run fuel (Word.exec i s) = some t := by
        simpa [FragmentV1Machine.run,Word.step_eq s i decoded] using ran
      have tailSafe := dataSafe_tail a fuel s i decoded safe
      have rest := ih (Word.exec i s) compatible tailSafe tail
      have first := Word.exec_immutable i s compatible (safe.2 0 (by omega) s rfl i decoded)
      intro r member readonly addr inside
      exact (rest r member readonly addr inside).trans (first r member readonly addr inside)

/-- The entry invariant supplies the readonly image region and its extent.
Then old all-prefix DataSafe supplies placement at every actual run prefix.
This theorem applies equally to a new run once new DataSafe is established. -/
theorem placed_of_safe_run (words : List (BitVec 32)) (base : Addr)
    (a : EntryInput) (fuel : Nat) (s t : FragmentV1Machine.State)
    (compatible : Word.CompatibleRegions s) (safe : DataSafe a fuel s)
    (ran : FragmentV1Machine.run fuel s = some t) (placed : Placed words base s.machine.mem)
    (image : Region) (member : image ∈ s.entry.regions) (readonly : image.writable = false)
    (contains : ∀ j, j < words.length → ∀ k, k < 4 →
      image.Contains (base+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k)) :
    Placed words base t.machine.mem := by
  have immutable := dataSafe_run_immutable a fuel s t compatible safe ran
  exact Word.placed_of_memory_frame words base _ _ placed
    (fun j hj k hk => immutable image member readonly _ (contains j hj k hk))

theorem dataSafe_store_outside_readonly (a : EntryInput) (fuel : Nat) (initial s : FragmentV1Machine.State)
    (safe : DataSafe a fuel initial) (k : Nat) (before : k < fuel)
    (ran : FragmentV1Machine.run k initial = some s) (compatible : Word.CompatibleRegions s)
    (i : Instr) (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i)
    (base : Addr) (bytes : Nat) (stored : (base,bytes) ∈ Conformance.stores i s.machine)
    (region : Region) (member : region ∈ s.entry.regions) (readonly : region.writable = false)
    (addr : Addr) (contains : region.Contains addr) : ¬ AddressUse.Window base bytes addr := by
  rintro ⟨offset,inside,equation⟩
  exact Word.write_outside_immutable s compatible base bytes
    (safe.2 k before s ran i decoded _ (Word.store_access i s.machine base bytes stored))
    region member readonly addr contains offset inside equation

theorem placed_prefix_of_entry (p : Program) (image : Artifact) (a : EntryInput) (m : Mem)
    (initial t : FragmentV1Machine.State) (contract : InputContract p a m)
    (entry : ArtifactEntryFor p image a initial) (fuel k : Nat) (within : k ≤ fuel)
    (safe : DataSafe a fuel initial) (ran : FragmentV1Machine.run k initial = some t) :
    Placed image.words a.imageBase t.machine.mem := by
  have regions : initial.entry.regions = entryRegions p a := by
    rw [entry.canonical]
    rfl
  have compatible : Word.CompatibleRegions initial := by
    unfold Word.CompatibleRegions
    rw [regions]
    exact contract.2.2.2.2.2.2.2.1
  have prefixSafe : DataSafe a k initial :=
    ⟨safe.1,fun j hj state run instruction decoded event member =>
      safe.2 j (by omega) state run instruction decoded event member⟩
  let imageRegion : Region := ⟨"$image",.constant,a.imageBase,a.imageBytes,4,false⟩
  apply placed_of_safe_run image.words a.imageBase a k initial t compatible prefixSafe ran entry.placed imageRegion
  · rw [regions]
    simp [imageRegion,entryRegions]
  · rfl
  · intro j hj byte hb
    change a.imageBase.toNat ≤ (a.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 byte).toNat ∧
      (a.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 byte).toNat < a.imageBase.toNat+a.imageBytes
    have coordinate : a.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 byte =
        a.imageBase+BitVec.ofNat 64 (4*j+byte) := by simp [BitVec.ofNat_add,BitVec.add_assoc]
    have bound := entry.noWrap
    rw [entry.extent] at bound ⊢
    rw [coordinate,AddressUse.coordinate_toNat a.imageBase (4*j+byte) (by omega)]
    constructor <;> omega

theorem codePC_coordinate (words : List (BitVec 32)) (bitmap : List Bool) (base pc : Addr)
    (aligned : base.toNat%4 = 0) (valid : CodePC words bitmap base pc) :
    pc = base+BitVec.ofNat 64 (4*((pc.toNat-base.toNat)/4)) := by
  have lower : base.toNat ≤ pc.toNat := valid.2.1.1
  have pcAligned := valid.1
  have coordinate : base.toNat+4*((pc.toNat-base.toNat)/4) = pc.toNat := by omega
  apply BitVec.eq_of_toNat_eq
  rw [AddressUse.coordinate_toNat base _ (by rw [coordinate]; exact pc.isLt)]
  exact coordinate.symm

/-- The old safety/fetch witness and finite x6 instruction check establish the
frame base on every actual old prefix. This is usable before constructing the
new all-prefix safety witness. -/
theorem frame_at_prefix (p : Program) (image : Artifact) (a : EntryInput) (m : Mem)
    (initial : FragmentV1Machine.State) (contract : InputContract p a m)
    (entry : ArtifactEntryFor p image a initial) (codeWords : Nat) (laws : PlacementLaws image codeWords)
    (checked : AddressUse.checkFrameRegister image.words.toArray codeWords = true)
    (fuel : Nat) (safe : DataSafe a fuel initial)
    (fetched : FetchedPCsValid image.words image.codeBitmap fuel initial)
    (k : Nat) (within : k ≤ fuel) (t : FragmentV1Machine.State)
    (ran : FragmentV1Machine.run k initial = some t) : t.machine.x 6 = initial.machine.x 6 := by
  induction k generalizing t with
  | zero =>
    have eq : initial = t := Option.some.inj ran
    exact congrArg (fun s => s.machine.x 6) eq.symm
  | succ k ih =>
    rw [Word.run_add k 1 initial] at ran
    cases atPrefix : FragmentV1Machine.run k initial with
    | none => simp [atPrefix] at ran
    | some middle =>
      have last : FragmentV1Machine.run 1 middle = some t := by simpa [atPrefix] using ran
      have prior := ih (by omega) middle atPrefix
      have projection := congrArg (Option.map FragmentV1Machine.State.machine) atPrefix
      have raw : Arm64.run k initial.machine = some middle.machine :=
        (FragmentV1Machine.run_projection k initial).symm.trans projection
      have pc := fetched k (by omega) middle.machine raw
      have input : initial.entry.input = a := safe.1
      rw [input] at pc
      have bound := laws.codePC pc
      obtain ⟨i,decoded,preserves⟩ := AddressUse.frame_register_checked image.words.toArray codeWords checked
        ((middle.machine.pc.toNat-a.imageBase.toNat)/4) bound
      have placed := placed_prefix_of_entry p image a m initial middle contract entry fuel k (by omega) safe atPrefix
      have instruction := fetch_checked image.words.toArray a.imageBase middle.machine (by simpa using placed) _ i
        (codePC_coordinate image.words image.codeBitmap a.imageBase middle.machine.pc entry.aligned pc) decoded
      have eq : Word.exec i middle = t := by
        simpa [FragmentV1Machine.run,Word.step_eq middle i instruction] using last
      rw [← eq]
      exact (AddressUse.keepsFrame_sound i preserves middle.machine).trans prior

end Layout.SafetyFrames
