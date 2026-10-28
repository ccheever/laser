import SClean.Split.Projection
import SClean.PromotionWitness
import SClean.ReferenceContract
import SPromote.TargetLookup

/-!
[inferred] Source safety is available at every fresh placement, not just the
placement chosen in Run. Retaining those returning executions permits a local
read argument to choose a placement that excludes a particular address.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use actual admitted source executions to establish read provenance.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev Placement (run : Run) := {base : Nat // ReferenceEntry.Space run.a base run.target}

def reference (run : Run) (placement : Placement run) : FragmentV1Machine.State :=
  ReferenceEntry.state run.a placement.val run.target

def host (run : Run) : Addr := run.target.entry.machine.x 30

theorem host_initial (run : Run) : host run = run.target.machine.x 30 := by
  rw [host,run.entry.canonical]
  rfl

/-- A residual real source execution, independent of any cleaned row. -/
def Certified (run : Run) (placement : Placement run) (state : FragmentV1Machine.State) : Prop :=
  state.entry = (reference run placement).entry ∧
  ∃ instructions,
    Word.Located SPromote.promotedImage instructions state ∧
    Word.Safe instructions state ∧
    SPromote.AccessClass.Path run.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken instructions state ∧
    (Word.execute instructions state).machine.pc = host run

theorem reference_certified (run : Run) (placement : Placement run) :
    Certified run placement (reference run placement) := by
  have contract := ReferenceContract.admitted run.a run.memory run.target
    run.contract run.machine run.entry placement.property
  have machine := ReferenceEntry.machine run.a placement.val run.memory run.target run.machine
  have entry := ReferenceEntry.artifact run.a placement.val run.target placement.property run.entry
  obtain ⟨_ir,_fuel,_result,_observation,instructions,_started,_ran,_observed,
    located,safe,scope,returned,_machineObserved,_abi⟩ :=
    PromotionWitness.paired _ _ _ contract machine entry
  refine ⟨rfl,instructions,located,safe,scope,?_⟩
  exact returned.trans (host_initial run).symm

theorem index_unique (base : Addr) (left right : Nat)
    (leftBound : left < 8985) (rightBound : right < 8985)
    (same : base+BitVec.ofNat 64 (4*left) = base+BitVec.ofNat 64 (4*right)) :
    left = right := by
  have words : BitVec.ofNat 64 (4*left) = BitVec.ofNat 64 (4*right) := by
    bv_omega
  have numeric := congrArg BitVec.toNat words
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*left < 2^64 by omega),
    Nat.mod_eq_of_lt (show 4*right < 2^64 by omega)] at numeric
  omega

theorem source_lookup (index : Nat) (bound : index < 8985) :
    SPromote.promotedImage.intentions[index]? = some (Position.source index) := by
  have inside : index < SPromote.promotedImage.intentions.length := by
    rw [SPromote.DecodeFacts.instruction_count]
    exact bound
  have lookup := SPromote.TargetLookup.instruction index bound
  change Position.source index = SPromote.promotedImage.intentions[index]?.getD (.branch false 0) at lookup
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at lookup
  rw [List.getElem?_eq_getElem inside,lookup]

theorem source_current (run : Run) (placement : Placement run)
    (state : FragmentV1Machine.State) (index : Nat) (bound : index < 8985)
    (entry : state.entry = (reference run placement).entry)
    (pc : state.machine.pc = BitVec.ofNat 64 placement.val+BitVec.ofNat 64 (4*index))
    (instruction : Arm64.Instr)
    (located : ∃ j, j < SPromote.promotedImage.intentions.length ∧
      SPromote.promotedImage.intentions[j]? = some instruction ∧
      state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*j)) :
    instruction = Position.source index := by
  obtain ⟨j,within,lookup,position⟩ := located
  rw [SPromote.DecodeFacts.instruction_count] at within
  have base : state.entry.input.imageBase = BitVec.ofNat 64 placement.val := by
    rw [entry]
    rfl
  rw [base,pc] at position
  have same := index_unique _ index j bound within position
  subst j
  exact Option.some.inj (lookup.symm.trans (source_lookup index bound))

theorem host_not_code (run : Run) (placement : Placement run)
    (index : Nat) (bound : index < 8985) :
    host run ≠ BitVec.ofNat 64 placement.val+BitVec.ofNat 64 (4*index) := by
  have artifact := ReferenceEntry.artifact run.a placement.val run.target placement.property run.entry
  intro same
  apply artifact.returnOutside
  change (BitVec.ofNat 64 placement.val).toNat ≤ (run.target.machine.x 30).toNat ∧
    (run.target.machine.x 30).toNat < (BitVec.ofNat 64 placement.val).toNat+4*SPromote.promotedImage.words.length
  rw [←host_initial run,same,SPromote.DecodeFacts.word_count,
    Lower.add_toNat _ (4*index) (by
      rw [ReferenceEntry.base_value placement.property]
      have := placement.property.bound
      omega)]
  omega

/-- At a live code coordinate the certified returning path has a next word;
its source safety and scope follow from that actual path. -/
theorem certified_next (run : Run) (placement : Placement run)
    (state : FragmentV1Machine.State) (index : Nat) (bound : index < 8985)
    (certified : Certified run placement state)
    (pc : state.machine.pc = BitVec.ofNat 64 placement.val+BitVec.ofNat 64 (4*index)) :
    (∀ access ∈ Lower.accesses (Position.source index) state.machine, AccessAllowed state access) ∧
    SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken (Position.source index) state ∧
    Certified run placement (Word.exec (Position.source index) state) := by
  obtain ⟨entry,instructions,located,safe,scope,returned⟩ := certified
  cases instructions with
  | nil =>
    exact False.elim (host_not_code run placement index bound (returned.symm.trans pc))
  | cons instruction rest =>
    have current := source_current run placement state index bound entry pc instruction located.1
    subst instruction
    exact ⟨safe.1,scope.1,entry,rest,located.2,safe.2,scope.2,returned⟩

theorem missing (values : List Nat) :
    ∃ index, index < values.length+1 ∧ index ∉ values := by
  classical
  by_cases found : ∃ index, index < values.length+1 ∧ index ∉ values
  · exact found
  · have subset : ∀ index ∈ List.range (values.length+1), index ∈ values := by
      intro index member
      by_cases present : index ∈ values
      · exact present
      · exact False.elim (found ⟨index,List.mem_range.mp member,present⟩)
    have count := (List.nodup_range (n := values.length+1)).length_le_of_subset subset
    simp only [List.length_range] at count
    omega

/-- Fresh placement can additionally exclude any one concrete data address. -/
theorem placement_avoiding (run : Run) (address : Addr) :
    ∃ placement : Placement run,
      ¬ (placement.val ≤ address.toNat ∧ address.toNat < placement.val+36252) := by
  let regions := Fresh.forbidden run.a (run.target.machine.x 30) ++ [Fresh.hostRegion address]
  have length : regions.length = 9 := by simp [regions,Fresh.count]
  have small : ∀ region ∈ regions, region.bytes ≤ 2^57 := by
    intro region member
    rcases List.mem_append.mp member with old | extra
    · exact Fresh.small run.a run.memory run.target run.contract run.entry _ region old
    · have same : region = Fresh.hostRegion address := List.mem_singleton.mp extra
      subst region
      change 1 ≤ 2^57
      decide
  obtain ⟨index,bound,unused⟩ := missing
    (regions.map (fun region => (region.base.toNat+region.bytes)/2^58))
  have count : index < 10 := by simpa [length] using bound
  have separated : ∀ region ∈ regions,
      index*2^58+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ index*2^58 := by
    intro region member
    have size := small region member
    have different : (region.base.toNat+region.bytes)/2^58 ≠ index := by
      intro same
      exact unused (List.mem_map.mpr ⟨region,member,same⟩)
    omega
  let placement : Placement run := ⟨index*2^58,{
    aligned := by omega
    bound := by omega
    separate := fun region member => separated region (List.mem_append_left _ member) }⟩
  refine ⟨placement,?_⟩
  have gap := separated (Fresh.hostRegion address) (List.mem_append_right _ (List.mem_singleton_self _))
  change index*2^58+2^33 ≤ address.toNat ∨ address.toNat+1 ≤ index*2^58 at gap
  change ¬ (index*2^58 ≤ address.toNat ∧ address.toNat < index*2^58+36252)
  omega

#print axioms reference_certified
#print axioms certified_next
#print axioms placement_avoiding
end SClean.Split.Control
