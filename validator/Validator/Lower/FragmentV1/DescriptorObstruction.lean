import Validator.Lower.FragmentV1.Interface

/-!
[observed] entryBuffers includes a private .frames buffer (FragmentV1Relation)
and start retains all supplied buffers (FragmentV1Exec). StateRel v2 excludes
that buffer from DescriptorRel, so no private descriptor home is required.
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

/-- A private buffer imposes no descriptor slot, even in an empty layout. -/
theorem private_ignored (a : EntryInput) (frame : Frame) (layout : FunctionFrame)
    (s : FragmentV1Machine.State) (buffer : Buffer) (h : buffer.role = .frames) :
    DescriptorRel a {frame with buffers := [buffer]} layout s := by
  intro actual hm hnot
  have same : actual = buffer := List.mem_singleton.mp hm
  subst actual
  exact False.elim (hnot h)

/-- Constant buffers forwarded under a formal parameter name still require
the parameter's descriptor. Only implicit pools can omit one. -/
theorem parameter_descriptor (a : EntryInput) (frame : Frame) (layout : FunctionFrame)
    (s : FragmentV1Machine.State) (buffer : Buffer)
    (h : DescriptorRel a frame layout s) (hm : buffer ∈ frame.buffers)
    (hprivate : buffer.role ≠ .frames) (hn : buffer.name ∈ layout.descriptors.map (·.name)) :
    ∃ home ∈ layout.descriptors, home.name = buffer.name := by
  obtain ⟨home, hh, he, _⟩ := h buffer hm hprivate (Or.inr hn)
  exact ⟨home, hh, he⟩

#print axioms private_ignored
#print axioms parameter_descriptor
#print axioms start_buffers
end DescriptorObstruction
end Validator.Lower.FragmentV1
