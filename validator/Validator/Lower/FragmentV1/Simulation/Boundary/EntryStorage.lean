import Validator.Lower.FragmentV1.Simulation.Boundary.EntryZeroing
import Validator.Showcase.LaneLemmas

/-!
[inferred] Zero full slots imply canonical scalar homes, independent of old
private bytes. This combines actual parameter captures and actual zero stores
to establish HomeStorage for the root frame.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve canonical high bytes before narrow stores.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem readLE_zero_byte (mem : Mem) (addr : Addr) (h : mem.readLE addr 8 = 0#64)
    (j : Nat) (hj : j < 8) : mem (addr+BitVec.ofNat 64 j) = 0#8 := by
  have he := Showcase.readLE_byte mem addr 8 j hj
  rw [h] at he
  simpa only [BitVec.extractLsb'_zero] using he.symm

theorem readLE_zero_low (mem : Mem) (addr : Addr) (h : mem.readLE addr 8 = 0#64)
    (bytes : Nat) : (mem.readLE addr bytes).setWidth 64 = 0#64 := by
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp only [BitVec.getLsbD_setWidth,hi,decide_true,Bool.true_and,BitVec.getLsbD_zero]
  by_cases hb : i < 8*bytes
  · have hi8 : i/8 < 8 := by omega
    have hib : i/8 < bytes := by omega
    have he := Showcase.readLE_byte mem addr bytes (i/8) hib
    rw [readLE_zero_byte mem addr h (i/8) hi8] at he
    have bits := congrArg (fun value : BitVec 8 => value.getLsbD (i%8)) he
    have hm : i%8 < 8 := Nat.mod_lt _ (by decide)
    simpa only [BitVec.getLsbD_extractLsb',hm,decide_true,Bool.true_and,
      BitVec.getLsbD_zero,Nat.mul_div_cancel_left,Nat.mul_comm,Nat.div_add_mod] using bits
  · exact BitVec.getLsbD_of_ge (mem.readLE addr bytes) i (by omega)

theorem zero_home_canonical (ty : Ty) (mem : Mem) (addr : Addr) (h : mem.readLE addr 8 = 0#64) :
    mem.readLE addr 8 = valueBits (ty.read mem addr) := by
  rw [h]
  cases ty with
  | bool =>
    have hm := readLE_zero_byte mem addr h 0 (by omega)
    simp only [BitVec.add_zero] at hm
    simp [Ty.read,valueBits,hm]
  | int width sign source =>
    cases width with
    | w8 => simpa only [Ty.read,valueBits,Width.bits,BitVec.setWidth_eq] using (readLE_zero_low mem addr h 1).symm
    | w16 => simpa only [Ty.read,valueBits,Width.bits,BitVec.setWidth_eq] using (readLE_zero_low mem addr h 2).symm
    | w32 => simpa only [Ty.read,valueBits,Width.bits,BitVec.setWidth_eq] using (readLE_zero_low mem addr h 4).symm
    | w64 => simpa only [Ty.read,valueBits,Width.bits,BitVec.setWidth_eq] using (readLE_zero_low mem addr h 8).symm
  | lane128 => exact (readLE_zero_low mem addr h 16).symm

attribute [local irreducible] preparationCode Word.execute SlotInitialized

theorem preparation_homeStorage (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    HomeStorage a entry.ctx.frame (Word.execute (preparationCode entry.homes) (lift p a raw)) := by
  have metadata := (h.allocation.2.2.1 entry.ctx.frame entry.frameMember).2.2.2.2.2.2.2.1
    entry.ctx.fn (function_member _ _ _ entry.root) entry.frameName.symm
  have hn : (entry.ctx.frame.homes.map (·.name)).Nodup := by
    rw [metadata.1]
    exact staticFrame_names p entry.ctx.fn entry.ctx.types entry.types
  have hlength := lookup_home_name _ _ _ entry.homes.logicalLengthLookup
  have hcapacity := lookup_home_name _ _ _ entry.homes.tokenCapacityLookup
  have params := preparation_parameter_values p candidate image h entry a raw ir he ha hir
  intro home hm
  cases hp : isParameter entry.ctx.fn home with
  | false =>
    have hf : home ∈ entry.ctx.frame.homes.filter (fun home => !isParameter entry.ctx.fn home) := by
      simp [hp,hm]
    obtain ⟨hi,hzero⟩ := preparation_zero_values p candidate image h entry a raw he ha home hf
    exact ⟨hi,fun _ _ => zero_home_canonical home.ty _ _ hzero⟩
  | true =>
    have names : entry.ctx.program.entry.logicalLength = home.name ∨ entry.ctx.program.entry.tokenCapacity = home.name := by
      unfold isParameter at hp
      rw [entry.parameters] at hp
      simpa using hp
    have same : home = entry.homes.logicalLength ∨ home = entry.homes.tokenCapacity := by
      rcases names with names | names
      · exact Or.inl (Hoare.member_eq_of_key hn hm
          (home_member _ _ _ entry.homes.logicalLengthLookup) (names.symm.trans hlength.symm))
      · exact Or.inr (Hoare.member_eq_of_key hn hm
          (home_member _ _ _ entry.homes.tokenCapacityLookup) (names.symm.trans hcapacity.symm))
    rcases same with rfl | rfl
    · refine ⟨params.1.1,fun _ _ => ?_⟩
      simp only [entry.lengthType,Ty.read,valueBits,Width.bits,BitVec.setWidth_eq]
    · refine ⟨params.2.1,fun _ _ => ?_⟩
      simp only [entry.capacityType,Ty.read,valueBits,Width.bits,BitVec.setWidth_eq]

#print axioms zero_home_canonical
#print axioms preparation_homeStorage
end Validator.Lower.FragmentV1.Simulation.Boundary
