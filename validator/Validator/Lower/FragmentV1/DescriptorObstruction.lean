import Validator.Lower.FragmentV1.Interface

/-!
[observed] entryBuffers includes a private .frames buffer (FragmentV1Relation)
and start retains all supplied buffers (FragmentV1Exec). AllocationValid gives
descriptors only to buffer parameters, whereas DescriptorRel includes .frames.
This prevents the requested root entry relation for the actual entry frame.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — expose the missing raw-ingress interface clause.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace DescriptorObstruction

private theorem returned_after (action : Except ε α) (value result : β)
    (h : (do let _ ← action; pure value) = .ok result) : result = value := by
  cases action <;> simp_all [bind, Except.bind, pure, Except.pure]

theorem start_buffers (p : Program) (name : Name) (inputs : List (Name × Value))
    (buffers : List Buffer) (mem : Mem) (initialized : Addr → Bool) (ir : Config)
    (h : start p name inputs buffers mem initialized = .ok ir) : ir.frame.buffers = buffers := by
  cases hf : p.function name with
  | error e => simp [start, hf, bind, Except.bind] at h
  | ok fn =>
    simp only [start, hf, bind, Except.bind] at h
    split at h
    · contradiction
    · cases ha : allocateFrame fn {mem,initialized} with
      | error e => simp only [ha] at h; contradiction
      | ok pair =>
        rcases pair with ⟨frame,state⟩
        simp only [ha] at h
        cases hs : inputs.foldlM (fun s (n,v) => Frame.write {frame with buffers} s n v) state with
        | error e => simp only [hs] at h; contradiction
        | ok next_ =>
          simp only [hs] at h
          have he := returned_after _ _ _ h
          subst ir
          rfl

theorem entryStart_buffers (p : Program) (a : EntryInput) (mem : Mem) (ir : Config)
    (h : entryStart p a mem = .ok ir) : ir.frame.buffers = entryBuffers p a := by
  cases hv : p.validate with
  | error e => simp [entryStart, startChecked, hv, bind, Except.bind] at h
  | ok u =>
    cases u
    simp only [entryStart, startChecked, hv, bind, Except.bind] at h
    exact start_buffers p p.entry.function _ _ mem _ ir h

theorem absent (a : EntryInput) (frame : Frame) (layout : FunctionFrame)
    (s : FragmentV1Machine.State) (buffer : Buffer) (hb : buffer ∈ frame.buffers)
    (hr : buffer.role ≠ .constant) (hn : buffer.name ∉ layout.descriptors.map (·.name)) :
    ¬ DescriptorRel a frame layout s := by
  intro h
  obtain ⟨home,hh,he,_⟩ := h buffer hb hr
  exact hn (List.mem_map.mpr ⟨home,hh,he⟩)

theorem allocation_absent (p : Program) (candidate : AllocationCandidate)
    (hvalid : AllocationValid p candidate) (fn : Function) (hf : fn ∈ p.functions)
    (layout : FunctionFrame) (hl : layout ∈ candidate.frames) (hname : fn.name = layout.function)
    (hn : p.entry.frameArea ∉ fn.params.filterMap (fun param => match param with
      | .buffer spec => some spec.name | _ => none)) :
    p.entry.frameArea ∉ layout.descriptors.map (·.name) := by
  obtain ⟨_,_,hframes,_⟩ := hvalid
  obtain ⟨_,_,_,_,_,_,_,hfunctions,_,_⟩ := hframes layout hl
  rw [(hfunctions fn hf hname).2.1]
  exact hn

def privateBuffer (p : Program) (a : EntryInput) : Buffer :=
  ⟨p.entry.frameArea,p.entry.frameArea,.frames,a.frames,p.entry.frameBytes,"u8",true⟩

theorem private_member (p : Program) (a : EntryInput) : privateBuffer p a ∈ entryBuffers p a := by
  simp [privateBuffer, entryBuffers]

theorem no_root_relation (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (fn : Function) (hf : fn ∈ p.functions)
    (hfn : fn.name = ir.frame.function) (hvalid : AllocationValid p image.allocation)
    (hbuffers : ir.frame.buffers = entryBuffers p a)
    (hn : p.entry.frameArea ∉ fn.params.filterMap (fun param => match param with
      | .buffer spec => some spec.name | _ => none)) :
    ¬ StateRel p image a ir s := by
  intro h
  obtain ⟨layout,hl,hname,_,hd⟩ := h.current
  apply absent a ir.frame layout s (privateBuffer p a)
    (hbuffers ▸ private_member p a) (by change BufferRole.frames ≠ .constant; decide) ?_ hd
  exact allocation_absent p image.allocation hvalid fn hf layout hl (hfn.trans hname.symm) hn

theorem no_entry_relation (p : Program) (image : Image) (a : EntryInput) (mem : Mem) (ir : Config)
    (s : FragmentV1Machine.State) (fn : Function) (hf : fn ∈ p.functions)
    (hfn : fn.name = ir.frame.function) (hvalid : AllocationValid p image.allocation)
    (hstart : entryStart p a mem = .ok ir)
    (hn : p.entry.frameArea ∉ fn.params.filterMap (fun param => match param with
      | .buffer spec => some spec.name | _ => none)) :
    ¬ StateRel p image a ir s :=
  no_root_relation p image a ir s fn hf hfn hvalid (entryStart_buffers p a mem ir hstart) hn

#print axioms no_root_relation
#print axioms start_buffers
#print axioms no_entry_relation
end DescriptorObstruction
end Validator.Lower.FragmentV1
