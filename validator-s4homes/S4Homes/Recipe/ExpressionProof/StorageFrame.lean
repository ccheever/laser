import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.SlotGeometry

import S4Homes.R3.ExpressionProof.StorageFrame
/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/StorageFrame.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Byte/initialization frames for private permanent slots and public
regions. These are effects proved for evaluation spills, not execution oracles.
-- @ref LLP 0002.003#34-producers — preserve canonical homes, descriptors and saved links across spills.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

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


#print axioms binding_memoryFrame
#print axioms descriptor_memoryFrame
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
