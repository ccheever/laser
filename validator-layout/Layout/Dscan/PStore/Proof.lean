import Layout.Dscan.Slices
import Layout.Dscan.Probes
import SDscan.Split.Bridge.Headline
import SDscan.Split.Line.BoundaryState
import SPromote.PublicCode
import Layout.Dscan.PStore.ReplayStores

/-! [observed] Slice P-store: `IndirectSlice true`, first proved by the 2026-11-01 one-hour spike. No slice is assumed here.
The census uses the frozen image, not an assembly-text approximation.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — measure the cost of retaining prefix policy after the proved substitutions.
-/
namespace Layout.Dscan.PStore
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def nonDirectStore (word : BitVec 32) : Bool :=
  match decode word with
  | some instruction => isStore instruction && !directFrame instruction
  | none => false

def storeIndices : List Nat := (List.range 4423).filter fun index =>
  nonDirectStore (oldWords[index]?.getD 0)

theorem changed_native_has_no_indirect_stores :
    [List.range' 1832 43,List.range' 3361 42,List.range' 4392 31,
      List.range' 4360 16,[3669,76]].all (fun indices => indices.all (fun index =>
        !nonDirectStore (SDscan.WordTransport.wordAt 4 index))) = true := by
  decide +kernel

theorem word58 : decode (SDscan.WordTransport.wordAt 4 58) =
    some (.memory false .x 0 1 (.offset 0)) := by decide +kernel

theorem word2622 : decode (SDscan.WordTransport.wordAt 4 2622) =
    some (.memory false .w 10 1 (.reg 0 .uxtx 0)) := by decide +kernel

/-- The full-byte reversal needed to turn dscan scope into layout's link
part. No alignment shortcut or instruction-sized exclusion is used. -/
theorem slots_outside {c : Candidate} {e : Entry c} (p : Pairing e)
    (address : Addr) (bytes : Nat)
    (scope : SPromote.Scope.Outside p.a.frames SPromote.Context.links address bytes) :
    ∀ slot ∈ p.policy.slots, ∀ byte, byte < 8 →
      ¬ Window address bytes (slot+BitVec.ofNat 64 byte) := by
  intro slot member byte small ⟨written,bound,equal⟩
  rw [p.slots] at member
  obtain ⟨offset,present,rfl⟩ := List.mem_map.mp member
  apply scope written bound offset present byte small
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using equal.symm

/-- Unlike read policy, dscan's existing Footprint already retains the
link protection needed by stores. Its good-slot parameter can be links. -/
theorem footprint_slots {c : Candidate} {e : Entry c} (p : Pairing e)
    (state : MState) (size : Size) (rt rn : Reg) (mode : Arm64.Address)
    (nonframe : rn ≠ 6)
    (footprint : SDscan.Split.Bridge.Footprint p.a SPromote.Context.links
      (.memory false size rt rn mode) state) :
    ∀ slot ∈ p.policy.slots, ∀ byte, byte < 8 →
      ¬ Window (Arm64.address state.machine rn mode).1 size.bytes
        (slot+BitVec.ofNat 64 byte) := by
  apply slots_outside p
  exact footprint.stores (by cases mode <;> simp_all [SDscan.Split.Bridge.DirectFrameStore])
    _ _ (by simp only [Arm64.Conformance.stores,List.mem_singleton])

def thresholdRegion (base : Addr) : Region :=
  ⟨SClean.PoolBytes.threshold.name,.constant,base,309,
    SClean.PoolBytes.threshold.alignment,false⟩

theorem threshold_region (a : EntryInput) (base : Addr)
    (found : a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,base⟩) :
    thresholdRegion base ∈ entryRegions lexerS3 a := by
  have constants : lexerS3.constants = [SClean.PoolBytes.threshold] := rfl
  have pool : thresholdRegion base ∈ poolRegions lexerS3 a := by
    simp only [poolRegions,constants,List.filterMap_cons,List.filterMap_nil,found,
      Option.map_some,thresholdRegion,SClean.PoolBytes.threshold_size,List.mem_cons,
      List.not_mem_nil,or_false]
  rw [SPromote.ShiftedRegions.split]
  exact List.mem_append_right _ (List.mem_cons_of_mem _ pool)

theorem paired_pools {c : Candidate} {e : Entry c} (p : Pairing e) (checked : check c = true) :
    thresholdRegion p.policy.oldPool ∈ entryRegions lexerS3 p.a ∧
    thresholdRegion p.policy.newPool ∈ entryRegions lexerS3 e.a := by
  have oldCode : c.map.oldCodeWords = 4423 := by
    simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1.1
  constructor
  · apply threshold_region
    rw [p.artifact.pools,p.oldPool]
    rfl
  · apply threshold_region
    rw [e.artifact.pools,p.newPool]
    change (oldImage.toArtifact.poolOffsets.map (fun pool =>
      (⟨pool.name,e.a.imageBase+BitVec.ofNat 64
        (4*c.map.newCodeWords+(pool.offset-4*c.map.oldCodeWords))⟩ : PoolPlacement))).find?
        (·.name == SClean.PoolBytes.threshold.name) = _
    rw [oldCode]
    rfl

theorem fixed_not_constant (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (constant : Region)
    (member : constant ∈ entryRegions lexerS3 a) (role : constant.role = .constant)
    (address : Addr) (fixed : FixedByte a address) : ¬constant.Contains address := by
  obtain ⟨region,present,inside⟩ := fixed
  have nonconstant := SPromote.ShiftedCompatibility.fixed_not_constant lexerS3 a region present
  have distinct : region ≠ constant := by intro same; exact nonconstant (same ▸ role)
  have admitted : region ∈ entryRegions lexerS3 a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ present
  have compatible := contract.2.2.2.2.2.2.2.1 region admitted constant member distinct
  rcases compatible with separate | image | image
  · intro contained
    unfold Region.Disjoint at separate
    unfold Region.Contains at inside contained
    omega
  · exact False.elim (nonconstant image.2.1)
  · exact False.elim (nonconstant image.2.2.1)

theorem pool_contains (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (base : Addr)
    (member : thresholdRegion base ∈ entryRegions lexerS3 a)
    (byte : Nat) (small : byte < 309) :
    (thresholdRegion base).Contains (base+BitVec.ofNat 64 byte) := by
  have nowrap := (contract.2.2.2.2.2.2.1 _ member).1
  change base.toNat+309 ≤ 2^64 at nowrap
  change base.toNat ≤ _ ∧ _ < base.toNat+309
  rw [Lower.add_toNat base byte (by omega)]
  omega

theorem store_pools {c : Candidate} {e : Entry c} (p : Pairing e) (checked : check c = true)
    (address : Addr) (bytes : Nat)
    (fixed : ∀ byte, byte < bytes → FixedByte p.a (address+BitVec.ofNat 64 byte)) :
    ∀ byte, byte < p.policy.poolBytes →
      ¬ Window address bytes (p.policy.oldPool+BitVec.ofNat 64 byte) ∧
      ¬ Window address bytes (p.policy.newPool+BitVec.ofNat 64 byte) := by
  have pools := paired_pools p checked
  intro byte small
  rw [p.poolBytes] at small
  constructor
  · rintro ⟨written,bound,same⟩
    have oldFixed := fixed written bound
    rw [←same] at oldFixed
    exact fixed_not_constant p.a p.memory p.contract _ pools.1 rfl _ oldFixed
      (pool_contains p.a p.memory p.contract _ pools.1 byte small)
  · rintro ⟨written,bound,same⟩
    have newFixed := fixed written bound
    unfold FixedByte at newFixed
    rw [p.fixed] at newFixed
    rw [←same] at newFixed
    exact fixed_not_constant e.a e.memory e.contract _ pools.2 rfl _ newFixed
      (pool_contains e.a e.memory e.contract _ pools.2 byte small)

theorem pool_region_readonly (a : EntryInput) (region : Region)
    (member : region ∈ poolRegions lexerS3 a) : region.writable = false := by
  obtain ⟨pool,_present,matched⟩ := List.mem_filterMap.mp member
  cases found : a.pools.find? (·.name == pool.name) with
  | none => simp only [found,Option.map_none] at matched; contradiction
  | some placement =>
    have same := Option.some.inj (by simpa only [found,Option.map_some] using matched)
    rw [←same]

theorem allowed_store_fixed (a : EntryInput) (state : MState) (address : Addr) (bytes : Nat)
    (regions : state.entry.regions = entryRegions lexerS3 a)
    (allowed : AccessAllowed state ⟨false,address,bytes⟩) :
    ∀ byte, byte < bytes → FixedByte a (address+BitVec.ofNat 64 byte) := by
  obtain ⟨nowrap,region,member,_regionNoWrap,lower,upper,writable,_source,_constant⟩ := allowed
  change address.toNat+bytes ≤ 2^64 at nowrap
  change region.base.toNat ≤ address.toNat at lower
  change address.toNat+bytes ≤ region.base.toNat+region.bytes at upper
  rw [regions,SPromote.ShiftedRegions.split] at member
  have fixed : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by
    rcases List.mem_append.mp member with fixed | other
    · exact fixed
    · rcases List.mem_cons.mp other with same | pool
      · subst region
        contradiction
      · have readonly := pool_region_readonly a region pool
        rw [readonly] at writable
        contradiction
  intro byte small
  refine ⟨region,fixed,?_⟩
  change region.base.toNat ≤ _ ∧ _ < region.base.toNat+region.bytes
  rw [Lower.add_toNat address byte (by omega)]
  omega

theorem access_store_of_scope {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) (env : AddressUse.Env) (state : MState)
    (size : Size) (rt rn : Reg) (mode : Arm64.Address)
    (direct : directFrame (.memory false size rt rn mode) = false)
    (scope : LinePolicy.StoreGuard p.a (.memory false size rt rn mode) state)
    (fixed : ∀ byte, byte < size.bytes →
      FixedByte p.a ((Arm64.address state.machine rn mode).1+BitVec.ofNat 64 byte)) :
    AccessAt p env (.memory false size rt rn mode) state := by
  have outside : p.policy.StoreOutside (Arm64.address state.machine rn mode).1 size.bytes := by
    constructor
    · apply slots_outside p
      exact scope (by
        cases mode <;> by_cases base : rn = 6 <;>
          simp_all [directFrame,SDscan.Split.Bridge.DirectFrameStore])
        _ _ (by simp only [Arm64.Conformance.stores,List.mem_singleton])
    · exact store_pools p checked _ _ fixed
  cases mode <;> cases size <;>
    by_cases targetLink : rt = 30 <;> by_cases baseFrame : rn = 6 <;>
    simp_all [AccessAt,site,directFrame,indexedGuards,Arm64.address]

theorem old_completed_policy {c : Candidate} {e : Entry c} (p : Pairing e) :
    SDscan.Split.Bridge.PrefixPolicy oldImage p.initial (LinePolicy.StoreGuard p.a) := by
  have first := SDscan.Split.refines_of_transfer 0 SShape.lexer_shaped_refines
    SDscan.Split.HelperIdent.proof
  have second := SDscan.Split.refines_of_transfer 1 first SDscan.Split.Bridge.inline_ident_row
  have third := SDscan.Split.refines_of_transfer 2 second SDscan.Split.Bridge.quote_row
  obtain ⟨run,input,_memory,target,_rest⟩ := SDscan.SourceWitness.paired 3 third
    p.a p.memory p.initial p.contract p.machine p.artifact
  obtain ⟨code,decoded,_safe,inCode,held,returned⟩ := LinePolicy.completed_path run
  rw [target] at decoded inCode returned
  rw [input,target] at held
  apply SDscan.Split.Bridge.prefix_policy oldImage p.initial (LinePolicy.StoreGuard p.a)
    code decoded inCode held returned
  have snapshot : p.initial.entry.machine = p.initial.machine := by rw [p.artifact.canonical]; rfl
  have admitted : p.initial.entry.input = p.a := by rw [p.artifact.canonical]; rfl
  simpa only [snapshot,admitted] using p.artifact.returnOutside

/-- Store scope on the EXACT prefix supplied by the frozen statement, even
if its completed old execution used a different source witness or fuel. -/
theorem prefix_store_scope {c : Candidate} {e : Entry c} (p : Pairing e)
    (run : OldExecution p) (k : Nat) (small : k < run.fuel) (state : MState) (instruction : Instr)
    (reached : FragmentV1Machine.run k p.initial = some state)
    (decoded : decode (state.machine.mem.readLE state.machine.pc 4) = some instruction) :
    LinePolicy.StoreGuard p.a instruction state := by
  obtain ⟨head,length,headDecoded,executed⟩ := SPromote.SourceExecution.path k p.initial state reached
  have headFetched : FetchedPCsValid oldImage.words oldImage.codeBitmap head.length p.initial := by
    intro j bound s ran
    exact run.fetched j (by omega) s ran
  have headCode := SClean.ExecutablePath.in_code oldImage head p.initial headDecoded headFetched
  have current := run.fetched k small state.machine (by
    rw [←FragmentV1Machine.run_projection,reached]
    rfl)
  have code : CodePC oldImage.words oldImage.codeBitmap state.entry.input.imageBase state.machine.pc := by
    rw [Word.run_entry reached]
    exact current
  have policy := old_completed_policy p
  have result := policy head instruction headDecoded headCode
    (by rw [executed]; exact decoded) (by rw [executed]; exact code)
  rw [executed] at result
  exact result

/-- The complete frozen P-store proposition. The environment does not enter
the address proof: store classification is deterministic for every Env. -/
theorem proof : IndirectSlice true := by
  intro c checked e p run typing k small state instruction reached decoded direct store
  have scope := prefix_store_scope p run k small state instruction reached decoded
  cases instruction <;> simp only [isStore] at store <;> try contradiction
  case memory load size rt rn mode =>
    cases load with
    | true => contradiction
    | false =>
      apply access_store_of_scope p checked (typing.env k) state size rt rn mode direct scope
      apply allowed_store_fixed p.a state (Arm64.address state.machine rn mode).1 size.bytes
      · rw [Word.run_entry reached,p.artifact.canonical]
        rfl
      · exact run.dataSafe.2 k small state reached _ decoded
          ⟨false,(Arm64.address state.machine rn mode).1,size.bytes⟩
          (by simp only [Lower.accesses,List.mem_singleton])
  case pair load width rt rt2 rn mode =>
    cases load <;> simp_all [AccessAt,site]

#print axioms changed_native_has_no_indirect_stores
#print axioms slots_outside
#print axioms footprint_slots
#print axioms store_pools
#print axioms access_store_of_scope
#print axioms old_completed_policy
#print axioms prefix_store_scope
#print axioms proof
end Layout.Dscan.PStore
