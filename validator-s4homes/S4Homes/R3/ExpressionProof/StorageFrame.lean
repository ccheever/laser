import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.SlotGeometry

/-!
[observed] Adapted from `Simulation/Expressions/StorageFrame.lean`; S3 remains unchanged.
[inferred] Byte/initialization frames for private permanent slots and public
regions. These are effects proved for evaluation spills, not execution oracles.
-- @ref LLP 0002.003#34-producers — preserve canonical homes, descriptors and saved links across spills.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SameBytes (s t : FragmentV1Machine.State) (addr : Addr) : Prop :=
  ∀ j, j < 8 → t.machine.mem (addr+BitVec.ofNat 64 j) = s.machine.mem (addr+BitVec.ofNat 64 j) ∧
    t.initialized (addr+BitVec.ofNat 64 j) = s.initialized (addr+BitVec.ofNat 64 j)

theorem SameBytes.read (s t : FragmentV1Machine.State) (addr : Addr) (h : SameBytes s t addr) :
    t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 :=
  Lower.readLE_congr _ _ _ _ (fun j hj => (h j hj).1)

theorem SameBytes.initialized (s t : FragmentV1Machine.State) (addr : Addr) (h : SameBytes s t addr)
    (hi : SlotInitialized s addr) : SlotInitialized t addr := fun j hj => (h j hj).2.trans (hi j hj)

theorem SameBytes.typed (s t : FragmentV1Machine.State) (addr : Addr) (h : SameBytes s t addr)
    (ty : Ty) (ht : ty ≠ .lane128) : ty.read t.machine.mem addr = ty.read s.machine.mem addr := by
  cases ty with
  | lane128 => contradiction
  | bool =>
    have hh := (h 0 (by decide)).1
    have hz (x : Addr) : x + BitVec.ofNat 64 0 = x := BitVec.add_zero x
    rw [hz] at hh
    simp only [Ty.read,hh]
  | int w sign kind =>
    have hb : w.bits/8 ≤ 8 := by cases w <;> decide
    change Value.bits w ((t.machine.mem.readLE addr (w.bits/8)).setWidth w.bits) =
      Value.bits w ((s.machine.mem.readLE addr (w.bits/8)).setWidth w.bits)
    apply congrArg (Value.bits w)
    apply congrArg (BitVec.setWidth w.bits)
    apply Lower.readLE_congr
    intro j hj
    exact (h j (by omega)).1

structure MemoryFrame (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State) : Prop where
  slots : ∀ layout ∈ image.allocation.frames, ∀ off ∈ permanent layout,
    SameBytes s t (a.frames+BitVec.ofNat 64 (layout.offset+off))
  host : ∀ j, j < 10 → SameBytes s t (a.frames+BitVec.ofNat 64 (8*j))
  publicMemory : ∀ r ∈ entryRegions p a, r.role ≠ .frames → ∀ addr, r.Contains addr →
    t.machine.mem addr = s.machine.mem addr
  publicInitialized : ∀ r ∈ entryRegions p a, r.role ≠ .frames → ∀ addr, r.Contains addr →
    t.initialized addr = s.initialized addr

theorem home_permanent (layout : FunctionFrame) (home : Home) (hh : home ∈ layout.homes) : home.offset ∈ permanent layout := by
  simp only [permanent,List.mem_append,List.mem_singleton]
  exact Or.inl (Or.inl (Or.inl (List.mem_map.mpr ⟨home,hh,rfl⟩)))

theorem descriptor_permanent (layout : FunctionFrame) (d : DescriptorHome) (hd : d ∈ layout.descriptors) :
    d.baseOffset ∈ permanent layout ∧ d.lengthOffset ∈ permanent layout := by
  have hb : d.baseOffset ∈ layout.descriptors.flatMap (fun d => [d.baseOffset,d.lengthOffset]) :=
    List.mem_flatMap.mpr ⟨d,hd,by simp⟩
  have hl : d.lengthOffset ∈ layout.descriptors.flatMap (fun d => [d.baseOffset,d.lengthOffset]) :=
    List.mem_flatMap.mpr ⟨d,hd,by simp⟩
  constructor <;> simp only [permanent,List.mem_append,List.mem_singleton]
  · exact Or.inl (Or.inl (Or.inr hb))
  · exact Or.inl (Or.inl (Or.inr hl))

theorem link_permanent (layout : FunctionFrame) : layout.savedLink ∈ permanent layout := by
  simp [permanent]

theorem binding_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (frame : Frame) (layout : FunctionFrame) (active : Bool)
    (hl : layout ∈ image.allocation.frames) (hm : MemoryFrame p image a s t)
    (hr : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r)
    (hb : BindingRel image a ir s frame layout active) : BindingRel image a ir t frame layout active := by
  intro binding hbinding
  obtain ⟨home,hh,hn,hty,halias,hvalue⟩ := hb binding hbinding
  have hslot := hm.slots layout hl home.offset (home_permanent layout home hh)
  have hread : t.machine.mem.readLE (homeAddress a layout home) 8 =
      s.machine.mem.readLE (homeAddress a layout home) 8 := hslot.read s t _
  let target := if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8 else homeAddress a layout home
  have htarget : SameBytes s t target := by
    unfold target
    split
    · rename_i hind
      obtain ⟨_,caller,_,ancestor,ha,_,ahome,hah,_,_,_,htarget,_⟩ := halias hind
      have he : s.machine.mem.readLE (homeAddress a layout home) 8 = homeAddress a ancestor ahome := by
        simpa only [if_pos hind] using htarget
      rw [he]
      exact hm.slots ancestor ha ahome.offset (home_permanent ancestor ahome hah)
    · exact hslot
  refine ⟨home,hh,hn,hty,?_,?_⟩
  · intro hind
    obtain ⟨hi,caller,hcaller,ancestor,ha,hfn,ahome,hah,hai,har,hat,htar,hbinding⟩ := halias hind
    refine ⟨hslot.initialized s t _ hi,caller,hcaller,ancestor,ha,hfn,ahome,hah,hai,har,hat,?_,hbinding⟩
    simpa only [hread] using htar
  · intro value hcell
    obtain ⟨htype,hbits⟩ := hvalue value hcell
    refine ⟨htype,?_⟩
    split at hbits
    · rename_i hcond
      rw [if_pos hcond]
      cases he : home.register with
      | none => simp [he] at hcond
      | some r => simpa only [he,Option.getD_some,hr home hh r he] using hbits
    · rename_i hcond
      rw [if_neg hcond,hread]
      exact ⟨htarget.initialized s t _ hbits.1,
        (htarget.typed s t _ binding.decl.ty (by rw [← hty]; exact allocation_home_scalar p candidate image h layout hl home hh)).trans hbits.2.1,
        (htarget.read s t _).trans hbits.2.2⟩

theorem descriptor_memoryFrame (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame)
    (hl : layout ∈ image.allocation.frames) (hm : MemoryFrame p image a s t)
    (h : DescriptorRel a frame layout s) : DescriptorRel a frame layout t := by
  intro buffer hb hn hp
  obtain ⟨d,hd,hn,hb,hlength,hib,hil⟩ := h buffer hb hn hp
  obtain ⟨hbase,hlen⟩ := descriptor_permanent layout d hd
  have hbase := hm.slots layout hl d.baseOffset hbase
  have hlen := hm.slots layout hl d.lengthOffset hlen
  have baseEq : a.frames+BitVec.ofNat 64 layout.offset+BitVec.ofNat 64 d.baseOffset =
      a.frames+BitVec.ofNat 64 (layout.offset+d.baseOffset) := by rw [BitVec.ofNat_add,BitVec.add_assoc]
  have lenEq : a.frames+BitVec.ofNat 64 layout.offset+BitVec.ofNat 64 d.lengthOffset =
      a.frames+BitVec.ofNat 64 (layout.offset+d.lengthOffset) := by rw [BitVec.ofNat_add,BitVec.add_assoc]
  refine ⟨d,hd,hn,?_,?_,?_,?_⟩
  · rw [baseEq]; exact (hbase.read s t _).trans (by simpa only [baseEq] using hb)
  · rw [lenEq]; exact (hlen.read s t _).trans (by simpa only [lenEq] using hlength)
  · rw [baseEq]; exact hbase.initialized s t _ (by simpa only [baseEq] using hib)
  · rw [lenEq]; exact hlen.initialized s t _ (by simpa only [lenEq] using hil)

#print axioms binding_memoryFrame
#print axioms descriptor_memoryFrame
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
