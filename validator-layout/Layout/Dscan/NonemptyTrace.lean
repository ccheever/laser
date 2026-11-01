import Layout.Dscan.Relation
import SDscan.Split.Vacuity

/-! [observed] A nonempty threshold-path probe. Admission is kernel checked;
the bounded execution report is evaluation evidence, not a kernel replay proof.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — distinguish a real nonempty execution probe from empty-input coverage.
-/
namespace Layout.Dscan.NonemptyTrace
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def input : EntryInput := { SDscan.Split.Vacuity.input with n := 5, tokenCapacity := 11 }
def bytes : Array (BitVec 8) := #[49,101,51,48,56] -- [observed] ASCII "1e308".
def sourceMemory (address : Addr) : BitVec 8 :=
  if input.source.toNat ≤ address.toNat then bytes[address.toNat-input.source.toNat]?.getD 10 else 10

def raw : Arm64.State := {
  pc := input.imageBase
  sp := 4294967296
  x := fun r => match r.val with
    | 0 => input.source | 1 => BitVec.ofNat 64 input.n | 2 => input.tokens
    | 3 => BitVec.ofNat 64 input.tokenCapacity | 4 => input.refusals
    | 5 => input.scratch | 6 => input.frames | _ => 0
  mem := Overlay oldImage.toArtifact input.imageBase sourceMemory }

def initial : MState := lift lexerS3 input raw

theorem artifactEntry : ArtifactEntryFor lexerS3 oldImage.toArtifact input initial := by
  have nowrap : input.imageBase.toNat+4*oldImage.words.length ≤ 2^64 := by
    change input.imageBase.toNat+4*(SDscan.imageAt 4).words.length ≤ 2^64
    rw [SDscan.word_count 4]; decide +kernel
  refine {
    compatible := SDscan.compatible 4
    extent := ?_
    pools := rfl
    placed := overlay_placed oldImage.toArtifact input.imageBase sourceMemory nowrap
    aligned := by decide +kernel
    poolBaseAligned := ?_
    noWrap := by decide +kernel
    entryInCode := (SDscan.Split.Vacuity.entry 4).entryInCode
    pc := rfl
    returnAligned := by change (0 : Addr).toNat % 4 = 0; decide +kernel
    returnOutside := (SDscan.Split.Vacuity.entry 4).returnOutside
    frameAligned := by decide +kernel
    frameNoWrap := by unfold Region.NoWrap; decide +kernel
    canonical := rfl }
  · change 24420 = 4*(SDscan.imageAt 4).words.length
    rw [SDscan.word_count 4]
  · intro pool member
    exact (SDscan.Split.Vacuity.entry 4).poolBaseAligned pool member

theorem machineEntry : MachineEntry lexerS3 oldImage.machine.mem oldImage.machine.initialized oldImage.machine.reg
    input initial.machine.mem initial := ⟨by intros; rfl,rfl,rfl,rfl,rfl,rfl,rfl,rfl,rfl⟩

theorem contract : InputContract lexerS3 input initial.machine.mem := by
  refine ⟨by decide +kernel,by decide +kernel,by decide +kernel,by decide +kernel,
    by decide +kernel,?_,?_,?_,by decide +kernel,?_⟩
  · have checked : (List.range 64).all (fun i =>
        initial.machine.mem (input.source+BitVec.ofNat 64 (input.n+i)) == 10) = true := by decide +kernel
    intro i bound
    exact beq_iff_eq.mp (List.all_eq_true.mp checked i (List.mem_range.mpr bound))
  · have checked : (entryRegions lexerS3 input).all (fun r =>
        decide (r.base.toNat+r.bytes ≤ 2^64 ∧ r.alignment > 0 ∧ r.base.toNat%r.alignment = 0)) = true := by decide +kernel
    intro region member
    change region.base.toNat+region.bytes ≤ 2^64 ∧ region.alignment > 0 ∧ region.base.toNat%region.alignment = 0
    exact of_decide_eq_true (List.all_eq_true.mp checked region member)
  · have checked : (entryRegions lexerS3 input).all (fun r =>
        (entryRegions lexerS3 input).all (fun s => decide (r ≠ s → r.Compatible s))) = true := by decide +kernel
    intro left leftMember right rightMember
    exact of_decide_eq_true (List.all_eq_true.mp (List.all_eq_true.mp checked left leftMember) right rightMember)
  · exact SPromote.CanonicalPools.matched lexerS3 oldImage.toArtifact input initial artifactEntry
      SPromote.CanonicalPools.lexer_distinct SPromote.CanonicalPools.lexer_unique

/-- [observed] All instructions are fetched/decoded from the actual evolving
memory. Match RET with a preceding BL's concrete continuation, not just a count. -/
def report : IO Unit := do
  let mut state := initial
  let mut seen : Array Nat := #[]
  let mut stack : List (Nat × Addr) := []
  let mut firstMatched : Option (Nat × Nat × Nat) := none
  for k in [:200000] do
    if state.machine.pc == initial.machine.x 30 then
      throw (IO.userError s!"returned before threshold coverage after {k} steps; visits {seen}; matched {firstMatched}")
    let word := (state.machine.pc.toNat-input.imageBase.toNat)/4
    if 2335 ≤ word && word ≤ 2340 && !seen.contains word then seen := seen.push word
    let instruction ← match decode (state.machine.mem.readLE state.machine.pc 4) with
      | none => throw (IO.userError s!"decode failed at step {k}, word {word}")
      | some i => pure i
    match instruction with
    | .branch true _ => stack := (word,state.machine.pc+4)::stack
    | .branchReg 30 true =>
      match stack with
      | (call,continuation)::rest =>
        if state.machine.readX 30 = continuation then
          if firstMatched.isNone then
            firstMatched := some (call,word,(continuation.toNat-input.imageBase.toNat)/4)
          stack := rest
        else throw (IO.userError s!"internal RET mismatch at step {k}, word {word}")
      | [] => pure ()
    | _ => pure ()
    state := Word.exec instruction state
    if seen.size = 6 && firstMatched.isSome then
      IO.println s!"threshold prefix reaches all 2335–2340 after {k+1} steps; visits {seen}; matched (BL,RET,continuation) {firstMatched}"
      return
  throw (IO.userError "nonempty probe exhausted 200000 steps")

#eval report
#print axioms artifactEntry
#print axioms machineEntry
#print axioms contract
end Layout.Dscan.NonemptyTrace
