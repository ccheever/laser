import SDscan.Split.HelperIdent.Setup

/-! [inferred] The exact helper body, including its entry guard and source
load, reaches the scalar continuation with the least-boundary answer.
Entry descriptor provenance remains supplied by the separate prefix proof.
-- @ref LLP 0002.003#34-producers — compose literal entry and NEON-loop executions.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure BodyResult (a : EntryInput) (s : FragmentV1Machine.State) (code : List Arm64.Instr) (stop : Nat) : Prop where
  located : Word.Located localImage code s
  safe : Word.Safe code s
  readonly : code.all SShape.Split.Values.Scan.readOnly = true
  returned : (Word.execute code s).machine.pc = s.entry.input.imageBase+7556
  cursor : ((Word.execute code s).machine.x 11).toNat = min stop (s.machine.x 10).toNat
  least : LeastBoundary (identKeep s.machine.mem a.source) (s.machine.x 11).toNat (a.n+1) stop
  bound : stop ≤ a.n

theorem body (a : EntryInput) (nSmall : a.n < 2^64) (s : FragmentV1Machine.State)
    (available : SourceAvailable a s) (descriptor : Descriptor a s)
    (inside : (s.machine.x 11).toNat < (s.machine.x 10).toNat)
    (lower : (s.machine.x 11).toNat ≤ a.n)
    (lf : byteAt s.machine.mem a.source a.n = 10)
    (pc : s.machine.pc = s.entry.input.imageBase+7328) :
    ∃ code stop, BodyResult a s code stop := by
  let guarded := Word.execute guardCode s
  have guard := guard_fields s.machine
  have gp : guarded.machine.x = s.machine.x := by rw [Word.execute_machine]; exact guard.2.1
  have memory : guarded.machine.mem = s.machine.mem := by rw [Word.execute_machine]; exact guard.2.2.2
  have initialized : guarded.initialized = s.initialized := by
    funext address
    exact (SShape.Split.Values.Scan.readOnly_frame guardCode s guard_readonly address).2
  have guardPC : guarded.machine.pc = guarded.entry.input.imageBase+7336 := by
    rw [Word.execute_machine,guard.1,if_neg (by omega),pc]
    change s.entry.input.imageBase+7328+8 = s.entry.input.imageBase+7336
    bv_omega
  have descriptorGuard : Descriptor a guarded := by
    constructor
    · rw [memory,gp]; exact descriptor.1
    · unfold FragmentV1Machine.AccessAllowed
      change (guarded.machine.x 6+8424).toNat+8 ≤ 2^64 ∧ _
      rw [gp]
      change _ ∧ ∃ region ∈ s.entry.regions, region.NoWrap ∧ _ ∧ _ ∧
        (if true then ∀ i, i < 8 → guarded.initialized (s.machine.x 6+8424+BitVec.ofNat 64 i) = true else _)
      rw [initialized]
      exact descriptor.2
  let prepared := Word.execute setupCode guarded
  have setup := setup_fields guarded.machine
  have prep11 : prepared.machine.x 11 = s.machine.x 11 := by rw [Word.execute_machine,setup.2.2.1,gp]
  have prep10 : prepared.machine.x 10 = s.machine.x 10 := by rw [Word.execute_machine,setup.2.1,gp]
  have prepSource : prepared.machine.x 1 = a.source := by rw [Word.execute_machine,setup.1]; exact descriptorGuard.1
  have prepMemory : prepared.machine.mem = s.machine.mem := by rw [Word.execute_machine,setup.2.2.2.2.1,memory]
  have prepPC : prepared.machine.pc = prepared.entry.input.imageBase+7368 := by
    rw [Word.execute_machine,setup.2.2.2.2.2,guardPC]
    change s.entry.input.imageBase+7336+32 = s.entry.input.imageBase+7368
    bv_omega
  obtain ⟨tail,stop,result⟩ := loop a nSmall prepared (by rw [Word.execute_machine]; exact setup.2.2.2.1)
    (readonly_available a guarded setupCode (readonly_available a s guardCode available guard_readonly) setup_readonly)
    prepSource (by rw [prep11]; exact lower) (by rw [prepMemory]; exact lf) prepPC
  refine ⟨guardCode++setupCode++tail,stop,?_,?_,?_,?_,?_,?_,result.bound⟩
  · rw [Word.located_append,Word.located_append]
    exact ⟨⟨guard_located s pc,setup_located guarded guardPC⟩,result.located⟩
  · rw [Word.safe_append,Word.safe_append]
    exact ⟨⟨noAccess_safe guardCode (by decide +kernel) s,setup_safe a guarded descriptorGuard⟩,result.safe⟩
  · simp only [List.all_append,guard_readonly,setup_readonly,result.readonly,Bool.and_self]
  · rw [Word.execute_append,Word.execute_append]
    exact result.returned
  · rw [Word.execute_append,Word.execute_append,result.cursor,prep10]
  · have least := result.least
    rw [prepMemory,prep11] at least
    exact least

#print axioms body
end SDscan.Split.HelperIdent
