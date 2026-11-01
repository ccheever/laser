import Layout.Dscan.Relation
import Layout.Dscan.IdentityMap
import Layout.Dscan.Probes
import SDscan.Split.Vacuity

/-! [observed] One concrete identity pairing for the admitted Vacuity input.
This checks entry/relation consistency, not the universal entry slice.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exhibit the actual canonical entry before pricing transport.
-/
namespace Layout.Dscan.EntryChecks
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem artifact_identity : candidate.artifact = oldImage.toArtifact := by rfl

def entry : Entry candidate := {
  a := SDscan.Split.Vacuity.input
  memory := (SDscan.Split.Vacuity.target 4).machine.mem
  initial := SDscan.Split.Vacuity.target 4
  contract := SDscan.Split.Vacuity.contract 4
  machine := by rw [artifact_identity]; exact SDscan.Split.Vacuity.machine 4
  artifact := by rw [artifact_identity]; exact SDscan.Split.Vacuity.entry 4 }

def slots : List Addr := SPromote.Context.links.map (fun off => entry.a.frames+BitVec.ofNat 64 off)
def pool : Addr := entry.a.imageBase+24108

theorem slot_bounds (slot : Addr) (member : slot ∈ slots) : slot.toNat+8 ≤ pool.toNat := by
  have checked : slots.all (fun slot => decide (slot.toNat+8 ≤ pool.toNat)) = true := by decide +kernel
  exact of_decide_eq_true (List.all_eq_true.mp checked slot member)

theorem slot_separation (a b : Addr) (ha : a ∈ slots) (hb : b ∈ slots) (different : a ≠ b) :
    a.toNat+8 ≤ b.toNat ∨ b.toNat+8 ≤ a.toNat := by
  have checked : slots.all (fun a => slots.all (fun b =>
      decide (a = b ∨ a.toNat+8 ≤ b.toNat ∨ b.toNat+8 ≤ a.toNat))) = true := by decide +kernel
  exact (of_decide_eq_true (List.all_eq_true.mp (List.all_eq_true.mp checked a ha) b hb)).resolve_left different

def policy : MemoryPolicy := {
  keep := KeptByte entry.a
  slots := slots
  oldPool := pool
  newPool := pool
  poolBytes := 309
  hidden := by
    intro slot member address kept
    obtain ⟨off,present,rfl⟩ := List.mem_map.mp member
    exact kept.2 off present
  separate := by
    intro a ha b hb different address wa wb
    obtain ⟨i,hi,ea⟩ := wa
    obtain ⟨j,hj,eb⟩ := wb
    have ba := slot_bounds a ha
    have bb := slot_bounds b hb
    have gap := slot_separation a b ha hb different
    have equal := congrArg BitVec.toNat (ea.symm.trans eb)
    rw [coordinate_toNat a i (by change a.toNat+i < 2^64; change _ ≤ 1072684 at ba; omega),
      coordinate_toNat b j (by change b.toNat+j < 2^64; change _ ≤ 1072684 at bb; omega)] at equal
    omega
  poolSeparate := by
    intro slot member k hk
    have bound := slot_bounds slot member
    have no : ¬ Window slot 8 (pool+BitVec.ofNat 64 k) := by
      rintro ⟨j,hj,equal⟩
      have eq := congrArg BitVec.toNat equal
      rw [coordinate_toNat pool k (by change 1072684+k < 2^64; omega),
        coordinate_toNat slot j (by change _ ≤ 1072684 at bound; omega)] at eq
      omega
    exact ⟨no,no⟩ }

def pairing : Pairing entry := {
  a := entry.a
  memory := entry.memory
  initial := entry.initial
  contract := entry.contract
  machine := SDscan.Split.Vacuity.machine 4
  artifact := SDscan.Split.Vacuity.entry 4
  fixed := rfl
  frames := rfl
  gp := rfl
  sp := rfl
  flags := rfl
  vectors := rfl
  bytes := by intros; rfl
  ghosts := by intros; rfl
  policy := policy
  keep := rfl
  slots := rfl
  oldPool := rfl
  newPool := rfl
  poolBytes := rfl
  pool := by intros; rfl
  poolGhosts := by intros; rfl }

theorem slots_uninitialized (slot : Addr) (member : slot ∈ slots) :
    pairing.initial.initialized slot = false := by
  have checked : slots.all (fun slot => !pairing.initial.initialized slot) = true := by decide +kernel
  have absent := List.all_eq_true.mp checked slot member
  simpa using absent

theorem related_zero (run : OldExecution pairing) (typing : Typing run) :
    Related run typing 0 pairing.initial entry.initial := by
  have positive : 0 < run.fuel := by
    by_cases zero : run.fuel = 0
    · have equal : pairing.initial = run.final := by simpa [zero,FragmentV1Machine.run] using run.ran
      have normal := run.normal
      rw [← equal] at normal
      change (1048576 : Addr) = 0 at normal
      exact False.elim ((by decide : (1048576 : Addr) ≠ 0) normal)
    · omega
  refine ⟨by omega,rfl,rfl,rfl,?_,by intros; rfl,by intros; rfl,
    pairing.artifact.placed,?_,?_,by omega⟩
  · rw [typing.initial]
    refine ⟨?_,rfl,rfl,rfl,?_⟩
    · intro r
      by_cases lr : r.val = 30
      · simp only [entryEnv,lr,ite_true,value]
        have equal : r = (30 : Fin 31) := Fin.ext lr
        subst r
        exact Or.inl ⟨rfl,rfl⟩
      · simp only [entryEnv,lr,ite_false,value]
        rfl
    · apply policy.live_initial
      · intro address _; rfl
      · exact slots_uninitialized
      · intros; rfl
  · rw [artifact_identity]
    exact pairing.artifact.placed
  · intro _
    exact ⟨0,0,by decide,by decide +kernel,by rfl,by rfl⟩

#print axioms artifact_identity
#print axioms slot_bounds
#print axioms slot_separation
#print axioms slots_uninitialized
#print axioms related_zero
end Layout.Dscan.EntryChecks
