import SShape.Split.Control.NewlineCode
import SShape.Split.Control.Invariant
import SShape.Split.Control.LocalPath

/-! [inferred] All four newline boundaries demand the same real GP values.
Scratch registers and flags are dead there; the cursor is the sole live update.
-- @ref LLP 0002.003#34-producers — validate the local loop boundary demand relation.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def loopLive : List Nat := [6,9,10,11,12,13,15,19,20,21,22,23,24,25,26,27,28]

theorem loop_live_checked : [76,80,88,91].all (fun i => decide (live i = loopLive ∧ boundary i = true)) = true := by decide +kernel

theorem loop_live (index : Nat) (member : index ∈ [76,80,88,91]) : live index = loopLive ∧ boundary index = true :=
  of_decide_eq_true (List.all_eq_true.mp loop_live_checked index member)

theorem loop_flags_dead : 32 ∉ loopLive := by decide

theorem loop_data_frame (run : Run) (index next : Nat) (source target : FragmentV1Machine.State)
    (normal : Normal run index source target) (before : index ∈ [76,80,88,91]) (after : next ∈ [76,80,88,91])
    (sCode tCode : List Instr) (sWrites tWrites : List Nat)
    (sourceFrame : ∀ instruction ∈ sCode, stepFrame sWrites instruction = true)
    (targetFrame : ∀ instruction ∈ tCode, stepFrame tWrites instruction = true)
    (sDead : ∀ q ∈ loopLive, q ∉ sWrites) (tDead : ∀ q ∈ loopLive, q ∉ tWrites) :
    Agree (live next) (Word.execute sCode source).machine (Word.execute tCode target).machine := by
  rw [(loop_live next after).1]
  constructor
  · intro q member
    rw [execute_frame_register sWrites sCode sourceFrame source q (sDead q.val member),
      execute_frame_register tWrites tCode targetFrame target q (tDead q.val member)]
    exact normal.data.1 q (by rw [(loop_live index before).1]; exact member)
  · intro member
    exact False.elim (loop_flags_dead member)

 theorem framed_heap (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (sCode tCode : List Instr) (sWrites tWrites : List Nat)
    (sourceLocated : Word.Located STune.tunedImage sCode source) (targetLocated : Word.Located shapedImage tCode target)
    (sourceFrame : ∀ instruction ∈ sCode, stepFrame sWrites instruction = true)
    (targetFrame : ∀ instruction ∈ tCode, stepFrame tWrites instruction = true)
    (sLink : 30 ∉ sWrites) (tLink : 30 ∉ tWrites) : Heap run (Word.execute sCode source) (Word.execute tCode target) := by
  apply no_stores_heap run source target heap sCode tCode sourceLocated targetLocated
    (fun instruction member => frame_nonStoring _ _ (sourceFrame instruction member))
    (fun instruction member => frame_nonStoring _ _ (targetFrame instruction member))
  rw [execute_frame_register sWrites sCode sourceFrame source 30 sLink,
    execute_frame_register tWrites tCode targetFrame target 30 tLink]
  exact heap.link

 theorem pinned_source_located (code : Array Instr) (start count : Nat)
    (pin : code.toList = (List.range count).map (fun j => Certificate.source (start+j)))
    (limit : start+count ≤ 4419) (indices : List Nat) (bounds : ∀ offset ∈ indices, offset < count)
    (source : FragmentV1Machine.State) (base : Addr) (baseEq : source.entry.input.imageBase = base)
    (followed : machineFollows (codeAt code) (base+BitVec.ofNat 64 (4*start)) indices source.machine) :
    Word.Located STune.tunedImage (indices.map (codeAt code)) source := by
  rw [local_source_code code start count pin indices bounds]
  apply located_of_follows
  · rw [baseEq]
    exact follows_of_local code start Certificate.source base indices source
      (fun offset member => array_lookup code start count Certificate.source pin offset (bounds offset member)) followed
  · intro index member
    obtain ⟨offset,inside,rfl⟩ := List.mem_map.mp member
    have := bounds offset inside
    omega

 theorem pinned_target_located (code : Array Instr) (start count : Nat)
    (pin : code.toList = (List.range count).map (fun j => Certificate.target (start+j)))
    (limit : start+count ≤ 4359) (target : FragmentV1Machine.State) (base : Addr) (baseEq : target.entry.input.imageBase = base)
    (followed : machineFollows (codeAt code) (base+BitVec.ofNat 64 (4*start)) (List.range count) target.machine) :
    Word.Located shapedImage code.toList target := by
  have bounds : ∀ offset ∈ List.range count, offset < count := fun offset member => List.mem_range.mp member
  have global := follows_of_local code start Certificate.target base (List.range count) target
    (fun offset member => array_lookup code start count Certificate.target pin offset (bounds offset member)) followed
  rw [pin]
  have equal : (List.range count).map (fun j => Certificate.target (start+j)) =
      ((List.range count).map (start+·)).map Certificate.target := by rw [List.map_map]; rfl
  rw [equal]
  apply target_located_of_follows
  · rw [baseEq]; exact global
  · intro index member
    obtain ⟨offset,inside,rfl⟩ := List.mem_map.mp member
    have := bounds offset inside
    omega

 theorem pinned_source_projection (code : Array Instr) (start count : Nat)
    (pin : code.toList = (List.range count).map (fun j => Certificate.source (start+j)))
    (limit : start+count ≤ 4419) (tail : List Nat) (bounds : ∀ offset ∈ 0::tail, offset < count)
    (source : FragmentV1Machine.State) (base : Addr) (baseEq : source.entry.input.imageBase = base)
    (followed : machineFollows (codeAt code) (base+BitVec.ofNat 64 (4*start)) (0::tail) source.machine)
    (silent : ∀ offset ∈ tail, emitted (start+offset) = []) :
    project ((0::tail).map (codeAt code)) source = emitted start := by
  have global := follows_of_local code start Certificate.source base (0::tail) source
    (fun offset member => array_lookup code start count Certificate.source pin offset (bounds offset member)) followed
  rw [local_source_code code start count pin (0::tail) bounds]
  have allBounds : ∀ index ∈ (0::tail).map (start+·), index < 4419 := by
    intro index member
    obtain ⟨offset,inside,rfl⟩ := List.mem_map.mp member
    have := bounds offset inside
    omega
  rw [project_of_follows _ source (by rw [baseEq]; exact global) allBounds,List.map_cons,List.flatMap_cons,Nat.add_zero]
  have allEmpty : ∀ offsets : List Nat, (∀ offset ∈ offsets, emitted (start+offset) = []) →
      (offsets.map (start+·)).flatMap emitted = [] := by
    intro offsets
    induction offsets with
    | nil => intro _; rfl
    | cons offset rest ih =>
      intro allSilent
      rw [List.map_cons,List.flatMap_cons,allSilent offset (List.mem_cons_self ..),List.nil_append]
      exact ih (fun j member => allSilent j (List.mem_cons_of_mem offset member))
  rw [allEmpty tail silent,List.append_nil]

end SShape.Split.Control
