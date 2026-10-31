import SDscan.SourceWitness

/-! [inferred] Widened loads need only the actual entry-region snapshot and
initialized source bytes. These permissions survive every executed prefix.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — unaligned Q loads retain the complete access contract.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem initialized_mono (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (address : Addr) (initialized : state.initialized address = true) :
    (Word.execute code state).initialized address = true := by
  induction code generalizing state with
  | nil => exact initialized
  | cons instruction rest ih =>
    apply ih (Word.exec instruction state)
    change (state.initialized address || _) = true
    rw [initialized]
    rfl

 theorem source_prefix_initialized (run : Run 2) (code : List Arm64.Instr)
    (offset : Nat) (bound : offset < run.a.n+64) :
    (Word.execute code run.target).initialized (run.a.source+BitVec.ofNat 64 offset) = true :=
  initialized_mono code run.target _
    (Contract.source_initialized (after 2) run.a run.memory run.target run.contract run.machine offset bound)

 theorem source_read_prefix (run : Run 2) (code : List Arm64.Instr)
    (offset width : Nat) (positive : 0 < width) (bound : offset+width ≤ run.a.n+64) :
    AccessAllowed (Word.execute code run.target) ⟨true,run.a.source+BitVec.ofNat 64 offset,width⟩ := by
  have nowrap := Contract.source_noWrap run.a run.memory run.contract
  have base : (run.a.source+BitVec.ofNat 64 offset).toNat = run.a.source.toNat+offset :=
    Lower.add_toNat _ _ (by change run.a.source.toNat+(run.a.n+64) ≤ 2^64 at nowrap; omega)
  have regions : (Word.execute code run.target).entry.regions = entryRegions lexerS3 run.a := by
    rw [Word.execute_entry,run.entry.canonical]
    rfl
  refine ⟨?_,Contract.sourceRegion run.a,?_,nowrap,?_,?_,?_⟩
  · change (run.a.source+BitVec.ofNat 64 offset).toNat+width ≤ 2^64
    rw [base]
    change run.a.source.toNat+(run.a.n+64) ≤ 2^64 at nowrap
    omega
  · rw [regions]
    exact Contract.source_member run.a
  · change run.a.source.toNat ≤ (run.a.source+BitVec.ofNat 64 offset).toNat
    rw [base]
    omega
  · change (run.a.source+BitVec.ofNat 64 offset).toNat+width ≤ run.a.source.toNat+(run.a.n+64)
    rw [base]
    omega
  · change ∀ i, i < width → (Word.execute code run.target).initialized
      ((run.a.source+BitVec.ofNat 64 offset)+BitVec.ofNat 64 i) = true
    intro i hi
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    exact source_prefix_initialized run code (offset+i) (by omega)

 theorem quote_qread (run : Run 2) (code : List Arm64.Instr)
    (source : (Word.execute code run.target).machine.x 1 = run.a.source)
    (bound : ((Word.execute code run.target).machine.x 11).toNat ≤ run.a.n) :
    AccessAllowed (Word.execute code run.target)
      ⟨true,(Word.execute code run.target).machine.x 1+(Word.execute code run.target).machine.x 11,16⟩ := by
  rw [source]
  have permission := source_read_prefix run code ((Word.execute code run.target).machine.x 11).toNat
    16 (by decide) (by omega)
  simpa only [BitVec.ofNat_toNat, BitVec.setWidth_eq] using permission

#print axioms source_read_prefix
#print axioms quote_qread
end SDscan.Split.Quote
