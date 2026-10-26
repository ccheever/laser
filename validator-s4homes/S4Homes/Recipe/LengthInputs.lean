import S4Homes.Recipe.Contracts
import S4Homes.R3.ExpressionProof.LengthInputs
import S4Homes.R3.ExpressionProof.Validation
import S4Homes.R3.ExpressionProof.Inputs

/-!
[observed] Homes LengthInputs uses only source validation/allocation fields.
[inferred] Generalize its Static input over options; all source/name/descriptor lemmas are reused.
[inferred] Implicit pool lengths and forwarded parameter lengths are
separated by validated name disjointness, rather than by a runtime role guess.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — descriptor length leaves retain the original source buffer.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.LengthInputs
open Showcase.FragmentV1 R3.ExpressionProof
variable {options : LoweringOptions}
open FragmentV1Alloc
open Showcase.FragmentV1.Hoare.CoreRules
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem context_buffer_names (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static options p candidate image) (ir : Config) (ctx : Certificate.Context) (hc : Simulation.ContextAt p image ir ctx) :
    (ctx.frame.descriptors.map (·.name) ++ p.constants.map (·.name)).Nodup := by
  have ha := (h.allocation.2.2.1 ctx.frame hc.2.2.2.2.1).2.2.2.2.2.2.2.1
    ctx.fn (context_function_member p image ir ctx hc)
    (hc.2.2.2.1.trans hc.2.2.2.2.2.1.symm)
  have hnames := validated_buffer_names p ctx.fn ctx.types h.valid
    (context_function_member p image ir ctx hc) hc.2.2.2.2.2.2.1
  rw [static_buffer_names p ctx.fn ctx.types hc.2.2.2.2.2.2.1] at hnames
  rw [ha.2.1]
  exact hnames

private theorem context_descriptorRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static options p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (hc : Simulation.ContextAt p image ir ctx) (hd : DataRel p image a ir s) :
    DescriptorRel a ir.frame ctx.frame s := by
  obtain ⟨pc,hs⟩ := hd
  obtain ⟨layout,hl,hf,_,hdesc⟩ := hs.current
  have same : layout = ctx.frame := frame_unique p image h.valid h.allocation layout ctx.frame hl
    hc.2.2.2.2.1 (hf.trans hc.2.2.2.2.2.1.symm)
  subst layout
  exact hdesc

private theorem buffer_not_private (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (name : Name) (buffer : Buffer)
    (hd : DataRel p image a ir s) (hb : ir.frame.buffer name = .ok buffer)
    (hn : name ≠ p.entry.frameArea) : buffer.role ≠ .frames := by
  obtain ⟨pc,hs⟩ := hd
  obtain ⟨fn,hf,_,_,_,_,_,hprivate⟩ := hs.frameShape.1
  intro he
  exact hn ((buffer_name hb).symm.trans (hprivate buffer (buffer_member hb) he))

theorem pool_length (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static options p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (name : Name) (buffer : Buffer) (pool : Constant)
    (hc : Simulation.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hb : ir.frame.buffer name = .ok buffer) (hn : name ≠ p.entry.frameArea)
    (hp : p.constants.find? (·.name == name) = some pool) : buffer.length = pool.bytes.length := by
  have hpool := List.mem_of_find?_eq_some hp
  have hpoolName : pool.name = name := by simpa only [beq_iff_eq] using List.find?_some hp
  have hnames := List.nodup_append.mp (context_buffer_names p candidate image h ir ctx hc)
  have hdesc := context_descriptorRel p candidate image h a ir s ctx hc hd
  have hprivate := buffer_not_private p image a ir s name buffer hd hb hn
  have hconstant : buffer.role = .constant := by
    by_cases he : buffer.role = .constant
    · exact he
    · obtain ⟨d,hm,hdname,_⟩ := hdesc buffer (buffer_member hb) hprivate (Or.inl he)
      have hne := hnames.2.2 d.name (List.mem_map.mpr ⟨d,hm,rfl⟩)
        pool.name (List.mem_map.mpr ⟨pool,hpool,rfl⟩)
      exact False.elim (hne (hdname.trans ((buffer_name hb).trans hpoolName.symm)))
  obtain ⟨pc,hs⟩ := hd
  obtain ⟨region,hr,hregion,hbase,hlen,_,_,hpoolIdentity⟩ :=
    hs.constants ir.frame (by simp) buffer (buffer_member hb) hconstant
  have hname : buffer.name = region.name := hpoolIdentity
    (List.mem_map.mpr ⟨pool,hpool,hpoolName.trans (buffer_name hb).symm⟩)
  obtain ⟨actual,hm,hregion⟩ := List.mem_filterMap.mp hr
  cases hplace : a.pools.find? (·.name == actual.name) with
  | none => simp [poolRegions,hplace] at hregion
  | some placement =>
    have same : (⟨actual.name,.constant,placement.base,actual.bytes.length,actual.alignment,false⟩ : Showcase.FragmentV1.Region) = region := by
      simpa only [hplace,Option.map_some,Option.some.injEq] using hregion
    have hactual : actual = pool := name_injective hnames.2.1 hm hpool
      ((congrArg Showcase.FragmentV1.Region.name same).trans (hname.symm.trans ((buffer_name hb).trans hpoolName.symm)))
    subst actual
    rw [← same] at hlen
    exact hlen

theorem descriptor_length (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Recipe.Static options p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (name : Name) (buffer : Buffer) (d : DescriptorHome)
    (hc : Simulation.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hb : ir.frame.buffer name = .ok buffer) (hn : name ≠ p.entry.frameArea)
    (hlookup : FragmentV1Alloc.descriptor ctx.frame name = .ok d) :
    d ∈ ctx.frame.descriptors ∧
    s.machine.mem.readLE (a.frames+BitVec.ofNat 64 (ctx.frame.offset+d.lengthOffset)) 8 = BitVec.ofNat 64 buffer.length ∧
    SlotInitialized s (a.frames+BitVec.ofNat 64 (ctx.frame.offset+d.lengthOffset)) := by
  obtain ⟨pc,hs⟩ := hd
  have hdesc := context_descriptorRel p candidate image h a ir s ctx hc ⟨pc,hs⟩
  have hm : d ∈ ctx.frame.descriptors ∧ d.name = name := by
    unfold FragmentV1Alloc.descriptor FragmentV1Alloc.requireSome at hlookup
    cases he : ctx.frame.descriptors.find? (·.name == name) with
    | none => simp [he] at hlookup
    | some actual =>
      have same : actual = d := by simpa [he] using hlookup
      subst actual
      exact ⟨List.mem_of_find?_eq_some he,by simpa only [beq_iff_eq] using List.find?_some he⟩
  have hin : buffer.name ∈ ctx.frame.descriptors.map (·.name) :=
    List.mem_map.mpr ⟨d,hm.1,hm.2.trans (buffer_name hb).symm⟩
  obtain ⟨actual,ha,haname,hbase,hlen,hibase,hilength⟩ := hdesc buffer (buffer_member hb)
    (buffer_not_private p image a ir s name buffer ⟨pc,hs⟩ hb hn) (Or.inr hin)
  have same : actual = d := name_injective
    (List.nodup_append.mp (context_buffer_names p candidate image h ir ctx hc)).1 ha hm.1
    (haname.trans ((buffer_name hb).trans hm.2.symm))
  subst actual
  refine ⟨hm.1,?_,?_⟩
  · simpa only [BitVec.ofNat_add,BitVec.add_assoc] using hlen
  · simpa only [SlotInitialized,BitVec.ofNat_add,BitVec.add_assoc] using hilength

#print axioms pool_length
#print axioms descriptor_length
end Validator.Lower.FragmentV1.S4Homes.Recipe.LengthInputs
