import SDscan.Split.HelperIdent.AtPair
import SDscan.Split.HelperIdent.SlotFrames

/-! [inferred] Recover byte-at's incoming initialized homes from the actual
safe source callee path. Descriptor values come from the independently proved
source home typing invariant, including the conditional source-pointer load.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive callee resources from real source prefixes.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem safe_load_home (run : Run 0) (s : FragmentV1Machine.State) (lead tail : List Instr) (offset : Nat) (rt : Reg)
    (base : s.machine.x 6 = run.a.frames) (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904)
    (keepsBase : lead.all (SClean.RegisterPath.keeps 6) = true)
    (keepsSlot : lead.all (slotKeeps offset) = true) (reserved : ∀ i ∈ lead, ReservedInstruction i)
    (safe : Word.Safe (lead++(.memory true .x rt 6 (.offset (BitVec.ofNat 64 offset)))::tail) s) :
    SlotInitialized s (run.a.frames+BitVec.ofNat 64 offset) := by
  have split := (Word.safe_append lead _ s).mp safe
  let before := Word.execute lead s
  have beforeBase : before.machine.x 6 = run.a.frames := (SClean.RegisterPath.execute lead 6 s keepsBase).trans base
  have allowed := split.2.1 ⟨true,before.machine.x 6+BitVec.ofNat 64 offset,8⟩ (by
    simp only [Lower.accesses,Arm64.address,Recipe.read_reg,List.mem_singleton]
    rfl)
  have initialized := allowed.2.choose_spec.2.2.2.2
  have preserve := slot_code run.a.frames offset aligned bounded lead s base run.entry.frameNoWrap keepsSlot reserved
  intro byte bound
  have next := initialized byte bound
  rw [beforeBase] at next
  rw [←(preserve byte bound).2]
  exact next

theorem at_home_initialized (run : Run 0) (s : FragmentV1Machine.State) (base : s.machine.x 6 = run.a.frames)
    (pc : s.machine.pc = s.entry.input.imageBase+(5068#64))
    (safe : Word.Safe (atPath (atInside s.machine)) s) :
    (∀ offset ∈ [2224,2280], SlotInitialized s (run.a.frames+BitVec.ofNat 64 offset)) ∧
    (atInside s.machine = true → SlotInitialized s (run.a.frames+(2272#64))) := by
  have nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64 := by rw [base]; exact run.entry.frameNoWrap
  have located := at_located SShape.shapedImage at_in_source SShape.DecodeFacts.instruction_count s nowrap pc
  have first1 : atHead.take 1 = [one_target_instruction% 1267] := by decide +kernel
  have argSplit : ∀ inside : Bool, atPath inside = atHead.take 1++
      (.memory true .x (9#5) (6#5) (.offset (2224#64)))::(atPath inside).drop 2 := by decide +kernel
  have capSplit : ∀ inside : Bool, atPath inside = atHead.take 2++
      (.memory true .x (12#5) (6#5) (.offset (2280#64)))::(atPath inside).drop 3 := by decide +kernel
  have sourceSplit : atPath true = atHead++(.memory true .x (1#5) (6#5) (.offset (2272#64)))::(atRead.drop 1++atTail) := by decide +kernel
  have prefixReserved (lead tail : List Instr) (same : atPath (atInside s.machine) = lead++tail) : ∀ i ∈ lead, ReservedInstruction i :=
    source_reserved lead s ((Word.located_append _ _ _ _).mp (same ▸ located)).1
  constructor
  · intro offset member
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · apply safe_load_home run s (atHead.take 1) ((atPath (atInside s.machine)).drop 2) 2224 (9#5) base (by decide) (by decide) (by decide +kernel) (by decide +kernel)
        (prefixReserved _ _ (argSplit _))
      exact (argSplit (atInside s.machine)) ▸ safe
    · apply safe_load_home run s (atHead.take 2) ((atPath (atInside s.machine)).drop 3) 2280 (12#5) base (by decide) (by decide) (by decide +kernel) (by decide +kernel)
        (prefixReserved _ _ (capSplit _))
      exact (capSplit (atInside s.machine)) ▸ safe
  · intro inside
    have locatedTrue : Word.Located SShape.shapedImage (atPath true) s := by rw [←inside]; exact located
    apply safe_load_home run s atHead (atRead.drop 1++atTail) 2272 (1#5) base (by decide) (by decide) (by decide +kernel) (by decide +kernel)
      (source_reserved atHead s ((Word.located_append _ _ _ _).mp (sourceSplit ▸ locatedTrue)).1)
    exact sourceSplit ▸ (by rw [←inside]; exact safe)

theorem typed_home_source (run : Run 0) (s : FragmentV1Machine.State) (homes : Typing.Homes (Typing.environment run) s)
    (initialized : SlotInitialized s (run.a.frames+(2272#64))) :
    s.machine.mem.readLE (run.a.frames+(2272#64)) 8 = run.a.source := by
  have value := homes (2272,1) (by decide +kernel) (by change s.initialized (run.a.frames+(2272#64)) = true; simpa only [BitVec.add_zero] using initialized 0 (by decide))
  change s.machine.mem.readLE (run.a.frames+(2272#64)) 8 = run.a.source at value
  exact value

theorem typed_home_capacity (run : Run 0) (s : FragmentV1Machine.State) (homes : Typing.Homes (Typing.environment run) s)
    (initialized : SlotInitialized s (run.a.frames+(2280#64))) :
    s.machine.mem.readLE (run.a.frames+(2280#64)) 8 = BitVec.ofNat 64 (run.a.n+64) := by
  have value := homes (2280,3) (by decide +kernel) (by change s.initialized (run.a.frames+(2280#64)) = true; simpa only [BitVec.add_zero] using initialized 0 (by decide))
  change s.machine.mem.readLE (run.a.frames+(2280#64)) 8 = BitVec.ofNat 64 (run.a.n+64) at value
  exact value

theorem at_source_resources (run : Run 0) (s : FragmentV1Machine.State) (base : s.machine.x 6 = run.a.frames)
    (region : Recipe.frameRegion lexerS3 run.a ∈ s.entry.regions) (available : SourceAvailable run.a s)
    (homes : Typing.Homes (Typing.environment run) s) (pc : s.machine.pc = s.entry.input.imageBase+(5068#64))
    (safe : Word.Safe (atPath (atInside s.machine)) s) : AtResources run.a s := by
  have initialized := at_home_initialized run s base pc safe
  refine ⟨base,region,run.entry.frameNoWrap,?_,available,initialized.1,initialized.2,?_,?_⟩
  · have size := run.contract.1
    change run.a.n ≤ 16777214 at size
    omega
  · unfold atCapacity
    rw [base]
    exact typed_home_capacity run s homes (initialized.1 2280 (by simp))
  · intro inside
    unfold atSource
    rw [base]
    exact typed_home_source run s homes (initialized.2 inside)

#print axioms at_source_resources
end SDscan.Split.HelperIdent
