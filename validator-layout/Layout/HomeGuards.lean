import Layout.FrameGuards
import Validator.Lower.FragmentV1.Interface

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] ancestor-home pointers need a finite allocation/provenance proof, distinct from public source-buffer accesses.
namespace Layout.AddressUse
open Validator Arm64
open Showcase.FragmentV1
open Lower.FragmentV1

def HomePointer (image : Image) (a : EntryInput) (addr : Addr) : Prop :=
  ∃ frame ∈ image.allocation.frames, ∃ home ∈ frame.homes, addr = homeAddress a frame home

def checkHomeOffsets (allocation : AllocationCandidate) (f : FrameSpec) : Bool :=
  allocation.frames.all fun frame => frame.homes.all fun home => f.access (frame.offset+home.offset) 8

theorem home_pointer_guards (image : Image) (a : EntryInput) (f : FrameSpec) (policy : MemoryPolicy)
    (placed : FramePlacement policy f a.frames) (valid : f.check = true)
    (checked : checkHomeOffsets image.allocation f = true) (addr : Addr) (pointer : HomePointer image a addr) :
    (∀ k, k < 8 → policy.keep (addr+BitVec.ofNat 64 k)) ∧ policy.StoreOutside addr 8 := by
  obtain ⟨frame,frameMember,home,homeMember,rfl⟩ := pointer
  have frameChecked := List.all_eq_true.mp checked frame frameMember
  have homeChecked := List.all_eq_true.mp frameChecked home homeMember
  exact ⟨placed.load_guard policy f a.frames (frame.offset+home.offset) 8 homeChecked,
    placed.store_guard policy f a.frames valid (frame.offset+home.offset) 8 homeChecked⟩

/-- Extract the actual ancestor-home provenance already present in BindingRel.
The caller must still establish this relation at the relevant machine site;
endpoint Refines does not expose it. -/
theorem binding_indirect_pointer (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame) (active : Bool)
    (related : BindingRel image a ir s frame layout active) (binding : Binding)
    (member : binding ∈ frame.bindings)
    (indirect : ∀ home ∈ layout.homes, home.name = binding.decl.name → home.indirect = true) :
    ∃ home ∈ layout.homes, home.name = binding.decl.name ∧
      HomePointer image a (s.machine.mem.readLE (homeAddress a layout home) 8) := by
  obtain ⟨home,homeMember,name,_,points,_⟩ := related binding member
  have isIndirect := indirect home homeMember name
  obtain ⟨_,caller,_,ancestor,ancestorMember,_,ancestorHome,ancestorHomeMember,_,_,_,address,_⟩ := points isIndirect
  simp only [isIndirect,ite_true] at address
  exact ⟨home,homeMember,name,ancestor,ancestorMember,ancestorHome,ancestorHomeMember,address⟩

end Layout.AddressUse
