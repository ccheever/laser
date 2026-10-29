import STune.Split.Values.MemoryForms

/-!
[inferred] Direct LR saves and restores use the initialized-slot relation.
Ordinary scalar meanings omit LR, while its actual origin remains explicit.
-- @ref LLP 0002.003#34-producers — close actual saved-link memory semantics.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem saved_link (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (load : Bool) (offset : Addr) (member : offset.toNat ∈ SPromote.Context.links)
    (safe : ∀ event ∈ Lower.accesses (.memory load .x 30 6 (.offset offset)) source.machine,
      FragmentV1Machine.AccessAllowed source event) :
    Meaning run.a.imageBase
      (if load then ⟨Replay.update values.source 30 (Replay.atom 2 index 0),
        Replay.update values.target 30 (Replay.atom 2 index 0)⟩ else values)
      (Word.exec (.memory load .x 30 6 (.offset offset)) source).machine
      (Word.exec (.memory load .x 30 6 (.offset offset)) target).machine ∧
    DataAfter run (Word.exec (.memory load .x 30 6 (.offset offset)) source)
      (Word.exec (.memory load .x 30 6 (.offset offset)) target) := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  have bounds := SPromote.ProtectedMemory.link_bounds offset.toNat member
  let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
  have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; omega
  have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have ordinary : plain (.offset offset) := ⟨offset,Or.inl rfl⟩
  cases load with
  | true =>
    refine ⟨⟨environment,based,adrs,
      link_load_holds values.source environment source.machine left .x 6 (.offset offset) (by decide) ordinary _,
      link_load_holds values.target environment target.machine right .x 6 (.offset offset) (by decide) ordinary _⟩,?_⟩
    apply frame_fields run index source target _ _ pair (no_store_frame _ source rfl) (no_store_frame _ target rfl)
    rw [offsetEq]
    apply Links.private_link_load run.a.frames _ source target slot pair.sourceBase pair.targetBase
      (by rw [numeric]; exact member) pair.words
    have allowed := safe ⟨true,source.machine.x 6+offset,8⟩ (by
      simp only [Lower.accesses,Arm64.address,show source.machine.readX 6 true = source.machine.x 6 from rfl,
        Arm64.Size.bytes,List.mem_singleton])
    obtain ⟨_,_,_,_,_,_,initialized⟩ := allowed
    change ∀ byte, byte < 8 → source.initialized (source.machine.x 6+offset+BitVec.ofNat 64 byte) = true at initialized
    have first := initialized 0 (by decide)
    rw [pair.sourceBase,offsetEq] at first
    have zero : run.a.frames+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 0 =
        run.a.frames+BitVec.ofNat 64 (8*slot.val) := by bv_omega
    rw [zero] at first
    exact first
  | false =>
    have link : Links.Tagged run.a.imageBase (run.target.machine.x 30)
        ((Word.exec (.memory false .x 30 6 (.offset offset)) source).machine.x 30)
        ((Word.exec (.memory false .x 30 6 (.offset offset)) target).machine.x 30) := by
      change Links.Tagged run.a.imageBase (run.target.machine.x 30) ((Arm64.exec (.memory false .x 30 6 (.offset offset)) source.machine).x 30) ((Arm64.exec (.memory false .x 30 6 (.offset offset)) target.machine).x 30)
      rw [store_link_frame source.machine .x 30 6 (.offset offset) (by decide) ordinary,
        store_link_frame target.machine .x 30 6 (.offset offset) (by decide) ordinary]
      exact pair.link
    have memory : SPromote.MemoryFrame.EqualOn (SourceReads.Domain run.a)
        (Word.exec (.memory false .x 30 6 (.offset offset)) source)
        (Word.exec (.memory false .x 30 6 (.offset offset)) target) := by
      rw [offsetEq]
      exact SPromote.MemoryFrame.pair_frame _ source target _ _ pair.memory
        (link_store_frame run.a source (8*slot.val) (by rw [numeric]; exact member) pair.sourceBase)
        (link_store_frame run.a target (8*slot.val) (by rw [numeric]; exact member) pair.targetBase)
    have words : Links.LinkPairs run.a.frames (Links.Tagged run.a.imageBase (run.target.machine.x 30))
        (Word.exec (.memory false .x 30 6 (.offset offset)) source)
        (Word.exec (.memory false .x 30 6 (.offset offset)) target) := by
      rw [offsetEq]
      exact Links.private_link_store run.a.frames _ source target slot pair.sourceBase pair.targetBase run.entry.frameNoWrap pair.words pair.link
    exact ⟨⟨environment,based,adrs,
      store_holds values.source environment source.machine left .x 30 6 (.offset offset) (by decide) ordinary,
      store_holds values.target environment target.machine right .x 30 6 (.offset offset) (by decide) ordinary⟩,
      memory,link,words⟩

#print axioms saved_link
end STune.Split.Values
