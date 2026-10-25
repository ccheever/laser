import Validator.Lower.FragmentV1.Simulation.Boundary.ReturnCertificate

/-!
[inferred] Root result stores preserve the source relation by framing its
public bytes and declared private data slots. Evaluation/result slots carry
no source bindings.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain DataRel across result preparation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Certificate
set_option Elab.async false

def BytesAgree (s t : FragmentV1Machine.State) (addr : Addr) : Prop :=
  ∀ j, j < 8 → t.machine.mem (addr+BitVec.ofNat 64 j) = s.machine.mem (addr+BitVec.ofNat 64 j) ∧
    t.initialized (addr+BitVec.ofNat 64 j) = s.initialized (addr+BitVec.ofNat 64 j)

theorem bytesAgree_read (s t : FragmentV1Machine.State) (addr : Addr) (h : BytesAgree s t addr) :
    t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 :=
  Lower.readLE_congr _ _ _ _ (fun j hj => (h j hj).1)

theorem bytesAgree_initialized (s t : FragmentV1Machine.State) (addr : Addr)
    (h : BytesAgree s t addr) : SlotInitialized s addr → SlotInitialized t addr := by
  intro hi j hj
  exact (h j hj).2.trans (hi j hj)

theorem bytesAgree_typed (s t : FragmentV1Machine.State) (addr : Addr) (h : BytesAgree s t addr)
    (ty : Ty) (hn : ty ≠ .lane128) : ty.read t.machine.mem addr = ty.read s.machine.mem addr := by
  cases ty with
  | bool =>
    have he := (h 0 (by omega)).1
    simp only [BitVec.add_zero] at he
    simp only [Ty.read,he]
  | int w sign kind =>
    have hm : t.machine.mem.readLE addr (w.bits/8) = s.machine.mem.readLE addr (w.bits/8) := by
      apply Lower.readLE_congr
      intro j hj
      exact (h j (by cases w <;> simp_all [Width.bits] <;> omega)).1
    simp only [Ty.read,hm]
  | lane128 => exact False.elim (hn rfl)

structure RootFrame (p : Program) (image : Image) (a : EntryInput) (layout : FunctionFrame)
    (s t : FragmentV1Machine.State) : Prop where
  entry : t.entry = s.entry
  placed : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem
  publicBytes : ∀ r ∈ entryRegions p a, r.role ≠ .frames → ∀ addr, r.Contains addr →
    t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr
  homes : ∀ home ∈ layout.homes, BytesAgree s t (homeAddress a layout home)
  base : ∀ d ∈ layout.descriptors, BytesAgree s t (a.frames+BitVec.ofNat 64 (layout.offset+d.baseOffset))
  length : ∀ d ∈ layout.descriptors, BytesAgree s t (a.frames+BitVec.ofNat 64 (layout.offset+d.lengthOffset))
  link : BytesAgree s t (a.frames+BitVec.ofNat 64 (layout.offset+layout.savedLink))
  host : ∀ j, j < 10 → BytesAgree s t (a.frames+BitVec.ofNat 64 (8*j))
  regs : ∀ r : Fin 31, r ≠ 17 → t.machine.x r = s.machine.x r
  sp : t.machine.sp = s.machine.sp
  vec : ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r

private theorem root_binding (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (layout : FunctionFrame) (hc : ir.callers = [])
    (h : BindingRel image a ir s ir.frame layout true)
    (hh : ∀ home ∈ layout.homes, BytesAgree s t (homeAddress a layout home))
    (hn : ∀ home ∈ layout.homes, home.ty ≠ .lane128)
    (hr : ∀ home ∈ layout.homes, ∀ r, home.register = some r → r ≠ 17)
    (hregs : ∀ r : Fin 31, r ≠ 17 → t.machine.x r = s.machine.x r) :
    BindingRel image a ir t ir.frame layout true := by
  intro binding hm
  obtain ⟨home,hhome,hname,hty,halias,hvalue⟩ := h binding hm
  have hind : home.indirect = false := by
    cases hi : home.indirect with
    | false => rfl
    | true =>
      obtain ⟨_,caller,hcaller,_⟩ := halias hi
      simp [olderCallers,hc] at hcaller
  refine ⟨home,hhome,hname,hty,?_,?_⟩
  · intro hi
    simp only [hind,Bool.false_eq_true] at hi
  · intro value hv
    obtain ⟨haccept,represented⟩ := hvalue value hv
    refine ⟨haccept,?_⟩
    simp only [hind,Bool.false_eq_true,ite_false,Bool.not_false,Bool.and_true,Bool.true_and] at represented ⊢
    cases hreg : home.register with
    | some reg =>
      simp only [hreg,Option.isSome_some,ite_true,Option.getD_some] at represented ⊢
      exact (hregs reg (hr home hhome reg hreg)).trans represented
    | none =>
      simp only [hreg,Option.isSome_none,Bool.false_eq_true,ite_false] at represented ⊢
      obtain ⟨hi,ht,hbits⟩ := represented
      exact ⟨bytesAgree_initialized s t _ (hh home hhome) hi,
        (bytesAgree_typed s t _ (hh home hhome) binding.decl.ty (hty ▸ hn home hhome)).trans ht,
        (bytesAgree_read s t _ (hh home hhome)).trans hbits⟩

set_option maxHeartbeats 1000000 in
theorem root_data_transport (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (ctx : Context) (context : ContextAt p image ir ctx) (hc : ir.callers = [])
    (data : DataRel p image a ir s) (frame : RootFrame p image a ctx.frame s t)
    (hn : ∀ home ∈ ctx.frame.homes, home.ty ≠ .lane128) : DataRel p image a ir t := by
  obtain ⟨pc,relation⟩ := data
  obtain ⟨hp,ha,hfn,hname,hm,hframe,ht,hl⟩ := context
  have register := (h.allocation.2.2.1 ctx.frame hm).2.2.2.2.2.2.2.2.1
  have registers : ∀ home ∈ ctx.frame.homes, ∀ r, home.register = some r → r ≠ 17 := by
    intro home hh r hr he
    have hv := (register home hh r hr).1
    have hval := congrArg Fin.val he
    omega
  have descriptor (fr : Frame) (hd : DescriptorRel a fr ctx.frame (withPC s pc)) :
      DescriptorRel a fr ctx.frame (withPC t pc) := by
    intro buffer hb role needs
    obtain ⟨d,hd,hname,hbase,hlen,hib,hil⟩ := hd buffer hb role needs
    refine ⟨d,hd,hname,?_,?_,?_,?_⟩
    all_goals simp only [BitVec.add_assoc,← BitVec.ofNat_add,withPC_mem,withPC_initialized] at *
    · exact (bytesAgree_read s t _ (frame.base d hd)).trans hbase
    · exact (bytesAgree_read s t _ (frame.length d hd)).trans hlen
    · simpa only [SlotInitialized,withPC_initialized] using bytesAgree_initialized s t _ (frame.base d hd)
        (by simpa only [SlotInitialized,withPC_initialized] using hib)
    · simpa only [SlotInitialized,withPC_initialized] using bytesAgree_initialized s t _ (frame.length d hd)
        (by simpa only [SlotInitialized,withPC_initialized] using hil)
  obtain ⟨layout,hlayout,hfunction,hbinding,hdescriptor⟩ := relation.current
  have layoutEq := frame_unique p candidate image h layout ctx.frame hlayout hm (hfunction.trans hframe.symm)
  subst layout
  refine ⟨pc,{
    entryContract := by simpa only [withPC_entry,frame.entry] using relation.entryContract
    rawEntry := by simpa only [withPC_entry,frame.entry] using relation.rawEntry
    artifactEntry := by simpa only [withPC_entry,frame.entry] using relation.artifactEntry
    placed := frame.placed
    extent := relation.extent
    snapshot := by simpa only [withPC_entry,frame.entry] using relation.snapshot
    publicMemory := ?_
    publicInitialized := ?_
    current := ⟨ctx.frame,hm,hframe,?_,descriptor ir.frame hdescriptor⟩
    callers := by simp only [hc,List.not_mem_nil,false_implies,implies_true]
    control := relation.control
    completeControl := relation.completeControl
    suspendedControl := by simp only [hc,ControlContext.Suspended]
    frameShape := relation.frameShape
    cellShape := relation.cellShape
    homeStorage := ?_
    activeDistinct := relation.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := relation.constants
    frameBase := (frame.regs 6 (by decide)).trans relation.frameBase
    stack := frame.sp.trans (relation.stack.trans (by simp only [withPC_entry,frame.entry])) }⟩
  · intro r hr hn addr ha
    exact (frame.publicBytes r hr hn addr ha).1.trans (relation.publicMemory r hr hn addr ha)
  · intro r hr hn addr ha
    exact (frame.publicBytes r hr hn addr ha).2.trans (relation.publicInitialized r hr hn addr ha)
  · exact root_binding image a ir (withPC s pc) (withPC t pc) ctx.frame hc hbinding
      frame.homes hn registers frame.regs
  · intro fr hfr layout hlayout hfunction home hhome
    have frEq : fr = ir.frame := by simpa only [hc,List.map_nil,List.mem_singleton] using hfr
    subst fr
    have eqLayout := frame_unique p candidate image h layout ctx.frame hlayout hm (hfunction.trans hframe.symm)
    subst layout
    obtain ⟨hi,hcanonical⟩ := relation.homeStorage ir.frame (by simp) ctx.frame hm hframe home hhome
    refine ⟨bytesAgree_initialized s t _ (frame.homes home hhome) hi,?_⟩
    intro hind hreg
    exact (bytesAgree_read s t _ (frame.homes home hhome)).trans
      ((hcanonical hind hreg).trans (congrArg valueBits (bytesAgree_typed s t _ (frame.homes home hhome) home.ty (hn home hhome)).symm))
  · have saved := relation.savedLinks
    simp only [hc,List.map_nil,SavedLinkRel] at saved ⊢
    obtain ⟨hroot,layout,hm',hf',hi,hv⟩ := saved
    have eqLayout := frame_unique p candidate image h layout ctx.frame hm' hm (hf'.trans hframe.symm)
    subst layout
    exact ⟨hroot,ctx.frame,hm,hframe,bytesAgree_initialized s t _ frame.link hi,
      (bytesAgree_read s t _ frame.link).trans (hv.trans (by simp only [withPC_entry,frame.entry]))⟩
  · intro j hj
    obtain ⟨hi,hv⟩ := relation.savedHost j hj
    exact ⟨bytesAgree_initialized s t _ (frame.host j hj) hi,
      (bytesAgree_read s t _ (frame.host j hj)).trans (hv.trans (by simp only [withPC_entry,frame.entry]))⟩
  · obtain ⟨h18,h29,hvec⟩ := relation.reserved
    exact ⟨(frame.regs 18 (by decide)).trans (h18.trans (by simp only [withPC_entry,frame.entry])),
      (frame.regs 29 (by decide)).trans (h29.trans (by simp only [withPC_entry,frame.entry])),
      fun r hr hl => by
        change t.machine.v r = t.entry.machine.v r
        rw [frame.vec r hr hl,frame.entry]
        exact hvec r hr hl⟩

#print axioms root_data_transport
end Validator.Lower.FragmentV1.Simulation.Boundary
