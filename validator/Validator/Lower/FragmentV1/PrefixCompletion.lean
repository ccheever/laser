import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Prepend an encoded ingress prefix to a completed body without
changing the saved raw-entry snapshot. Every safety monitor is composed over
one actual run, including the first external return and raw-entry LR/ABI.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — public refinement starts before ingress.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Word

theorem raw_run_add (n m : Nat) (s : Arm64.State) :
    Arm64.run (n+m) s = (Arm64.run n s).bind (Arm64.run m) := by
  induction n generalizing s with
  | zero => simp [Arm64.run]
  | succ n ih =>
    simp only [Nat.succ_add, Arm64.run]
    cases h : Arm64.step s <;> simp [ih]

theorem run_suffix {n k : Nat} {s body t : FragmentV1Machine.State}
    (hbody : FragmentV1Machine.run n s = some body) (hn : n ≤ k)
    (ht : FragmentV1Machine.run k s = some t) :
    FragmentV1Machine.run (k-n) body = some t := by
  have h := run_add n (k-n) s
  rw [Nat.add_sub_of_le hn, hbody] at h
  exact h.symm.trans ht

theorem raw_run_suffix {n k : Nat} {s body t : Arm64.State}
    (hbody : Arm64.run n s = some body) (hn : n ≤ k) (ht : Arm64.run k s = some t) :
    Arm64.run (k-n) body = some t := by
  have h := raw_run_add n (k-n) s
  rw [Nat.add_sub_of_le hn, hbody] at h
  exact h.symm.trans ht

structure Prefix (image : Image) (a : EntryInput) (n : Nat)
    (s body : FragmentV1Machine.State) : Prop where
  run : FragmentV1Machine.run n s = some body
  data : DataSafe a n s
  fetch : FetchedPCsValid image.words image.codeBitmap n s
  stack : SPConstant n s
  immutable : Immutable s body
  reserved : ReservedConstant n s

theorem Prefix.raw_run {image : Image} {a : EntryInput} {n : Nat}
    {s body : FragmentV1Machine.State} (h : Prefix image a n s body) :
    Arm64.run n s.machine = some body.machine := by
  have hp := congrArg (Option.map FragmentV1Machine.State.machine) h.run
  exact (FragmentV1Machine.run_projection n s).symm.trans hp

theorem Prefix.data_add {image : Image} {a : EntryInput} {n m : Nat}
    {s body : FragmentV1Machine.State} (h : Prefix image a n s body)
    (g : DataSafe a m body) : DataSafe a (n+m) s := by
  refine ⟨h.data.1, ?_⟩
  intro k hk t ht i hi e he
  by_cases hn : k < n
  · exact h.data.2 k hn t ht i hi e he
  · exact g.2 (k-n) (by omega) t (run_suffix h.run (by omega) ht) i hi e he

theorem Prefix.fetch_add {image : Image} {a : EntryInput} {n m : Nat}
    {s body : FragmentV1Machine.State} (h : Prefix image a n s body)
    (g : FetchedPCsValid image.words image.codeBitmap m body) :
    FetchedPCsValid image.words image.codeBitmap (n+m) s := by
  have he := run_entry h.run
  intro k hk t ht
  by_cases hn : k < n
  · exact h.fetch k hn t ht
  · simpa only [he] using g (k-n) (by omega) t (raw_run_suffix h.raw_run (by omega) ht)

theorem Prefix.stack_add {image : Image} {a : EntryInput} {n m : Nat}
    {s body : FragmentV1Machine.State} (h : Prefix image a n s body)
    (g : SPConstant m body) : SPConstant (n+m) s := by
  have hsp : body.machine.sp = s.machine.sp := h.stack n (by omega) body.machine h.raw_run
  intro k hk t ht
  by_cases hn : k < n
  · exact h.stack k (by omega) t ht
  · exact (g (k-n) (by omega) t (raw_run_suffix h.raw_run (by omega) ht)).trans hsp

theorem Prefix.reserved_add {image : Image} {a : EntryInput} {n m : Nat}
    {s body : FragmentV1Machine.State} (h : Prefix image a n s body)
    (g : ReservedConstant m body) : ReservedConstant (n+m) s := by
  have first := h.reserved n (by omega) body.machine h.raw_run
  intro k hk t ht
  by_cases hn : k < n
  · exact h.reserved k (by omega) t ht
  · have tail := g (k-n) (by omega) t (raw_run_suffix h.raw_run (by omega) ht)
    exact ⟨tail.1.trans first.1, tail.2.1.trans first.2.1,
      fun r hl hu => (tail.2.2 r hl hu).trans (first.2.2 r hl hu)⟩

theorem Prefix.external_add {image : Image} {a : EntryInput} {n m : Nat}
    {s body : FragmentV1Machine.State} (h : Prefix image a n s body)
    (g : ExternalReturnOnlyAtCompletion image.words m body) :
    ExternalReturnOnlyAtCompletion image.words (n+m) s := by
  have he := run_entry h.run
  intro k hk t ht
  by_cases hn : k < n
  · exact ⟨fun _ => (h.fetch k hn t ht).2.1, fun heq => by omega⟩
  · have tail := g (k-n) (by omega) t (raw_run_suffix h.raw_run (by omega) ht)
    constructor
    · intro hlt
      simpa only [he] using tail.1 (by omega)
    · intro heq
      simpa only [he] using tail.2 (by omega)

/-- Located safe ingress paths derive the prefix monitors from image placement. -/
theorem prefix_of_path (p : Program) (image : Image) (a : EntryInput)
    (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (hp : ImagePlacement p image) (hm : FragmentV1Machine.Placed image.words a.imageBase s.machine.mem)
    (hsnap : s.entry.input = a) (hregions : s.entry.regions = entryRegions p a)
    (hcompat : CompatibleRegions s) (ha : a.imageBase.toNat % 4 = 0)
    (hn : a.imageBase.toNat+4*image.words.length ≤ 2^64) (hx : a.imageBytes = 4*image.words.length)
    (hl : Located image is s) (hs : Safe is s) : Prefix image a is.length s (execute is s) := by
  have hf := path_fetched p image is s hp (by simpa only [hsnap] using hm) hcompat
    (by simpa only [hsnap] using hregions) (by simpa only [hsnap] using ha)
    (by simpa only [hsnap] using hn) (by simpa only [hsnap] using hx) hl hs
  exact ⟨run_of_decodes is s hf.1, dataSafe is s hsnap hf.1 hs,
    fetchedPCsValid image.toArtifact is s hf.1 hf.2,
    spConstant is s hf.1 (fun i hi => hp.2.2.2.2.2.2.2.2.2.2.1 i (located_member image is s hl i hi)),
    execute_immutable is s hcompat hs,
    reservedConstant is s hf.1 (fun i hi => hp.2.2.2.2.2.2.2.2.2.2.1 i (located_member image is s hl i hi))⟩

#print axioms Prefix.external_add
#print axioms prefix_of_path
end Word

/-- Body completion restores the same raw link saved before ingress. -/
theorem MachineCompletion.prepend {image : Image} {a : EntryInput} {n : Nat}
    {s body : FragmentV1Machine.State} {o : Observation}
    (h : Word.Prefix image a n s body) (g : MachineCompletion image a body o) :
    MachineCompletion image a s o := by
  have he := Word.run_entry h.run
  obtain ⟨m, final, hrun, hnormal, hobs, hdata, hfetch, hexit, hsp, hlr, himm, habi, hreserved⟩ := g
  refine ⟨n+m, final, Word.run_trans h.run hrun, hnormal, hobs,
    h.data_add hdata, h.fetch_add hfetch, h.external_add hexit, h.stack_add hsp,
    ?_, ?_, ?_, h.reserved_add hreserved⟩
  · exact hlr.trans (congrArg (fun entry => entry.machine.x 30) he)
  · intro r hr hw addr ha
    have ht := himm r (by simpa only [he] using hr) hw addr ha
    exact ht.trans (h.immutable r hr hw addr ha)
  · simpa only [he] using habi

#print axioms MachineCompletion.prepend
end Validator.Lower.FragmentV1
