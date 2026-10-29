import SShape.Split.Safety.MemoryValues

/-!
[inferred] Identical effective addresses transfer source permissions and
initialization. Ordinary payloads preserve equal bytes; saved LR payloads use
an origin relation and are framed away from all ordinary reads.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve the real heap through retained loads and stores.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open STune.Split.Control (readByte BytesEqual LinkWords)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem saved_form (i : Nat) (bound : i < 4419) (load : Bool) (size : Size) (rn : Reg) (mode : Address)
    (actual : Certificate.source i = .memory load size 30 rn mode) :
    ∃ off, size = .x ∧ rn = 6 ∧ mode = .offset off ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∈ SPromote.Context.links := by
  have checked := Local.form_checked i bound
  rw [actual] at checked
  simp only [Local.form,↓reduceIte,Bool.and_eq_true] at checked
  cases mode with
  | offset off =>
    have fields := of_decide_eq_true checked.2
    exact ⟨off,fields.1,fields.2.1,rfl,fields.2.2.1,fields.2.2.2.1,fields.2.2.2.2⟩
  | reg _ _ _ | pre _ | post _ => simp at checked

theorem saved_load_value (state : Arm64.State) (off : Addr) :
    (Arm64.exec (.memory true .x 30 6 (.offset off)) state).x 30 = state.mem.readLE (state.x 6+off) 8 := by
  change (execMemory state true .x 30 6 (.offset off)).x 30 = _
  simp [execMemory,Arm64.address,writeback,State.writeX,State.readX,Arm64.Size.bytes,show (30 : Fin 31).val = 30 from rfl]

theorem saved_store_bytes (run : Run) (source target : FragmentV1Machine.State) (off : Addr)
    (member : off.toNat ∈ SPromote.Context.links)
    (left : source.machine.x 6 = run.a.frames) (right : target.machine.x 6 = run.a.frames)
    (bytes : BytesEqual (readByte run.a) source target) :
    BytesEqual (readByte run.a) (Word.exec (.memory false .x 30 6 (.offset off)) source)
      (Word.exec (.memory false .x 30 6 (.offset off)) target) := by
  obtain ⟨old,input,_state,_instructions⟩ := source_antecedent run
  have result := STune.Split.Control.saved_store_bytes old source target off member
  rw [input] at result
  exact result left right bytes

theorem memory_heap (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (related : Related run i source target)
    (load : Bool) (size : Size) (rt rn : Fin 31) (mode : Address)
    (actual : Certificate.source i = .memory load size (Recipe.reg rt) (Recipe.reg rn) mode)
    (primitive : Monitor.Primitive run.a (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) source)
    (safe : ∀ event ∈ Lower.accesses (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine, AccessAllowed source event) :
    Heap run (Word.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) source)
      (Word.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) target) := by
  let instruction := Instr.memory load size (Recipe.reg rt) (Recipe.reg rn) mode
  have form := memory_form i bound load size (Recipe.reg rt) (Recipe.reg rn) mode actual
  have scalar := form.1
  have plain := form.2.2.2.1
  have reserved : ReservedInstruction (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) := by
    have result := source_reserved i bound
    rw [actual] at result
    exact result
  have addresses := memory_address_equal run i source target bound related load size (Recipe.reg rt) (Recipe.reg rn) mode actual
  by_cases saved : rt.val = 30
  · have input : Recipe.reg rt = (30 : Reg) := BitVec.eq_of_toNat_eq (by simpa only [Recipe.reg_toNat,show (30 : Reg).toNat = 30 from rfl] using saved)
    rw [input] at actual safe primitive reserved ⊢
    obtain ⟨off,rfl,base,rfl,aligned,within,member⟩ := saved_form i bound load size (Recipe.reg rn) mode actual
    rw [base] at actual safe reserved ⊢
    have firstBase := related.heap.sourceBase
    have secondBase := related.heap.targetBase
    cases load with
    | true =>
      have allowed := safe _ (by simp only [Lower.accesses,List.mem_singleton]; rfl)
      obtain ⟨_nowrap,_region,_member,_bounded,_lower,_upper,initializedBytes⟩ := allowed
      have initialized := initializedBytes 0 (by change (0 : Nat) < 8; decide)
      have address : (Arm64.address source.machine 6 (.offset off)).1+BitVec.ofNat 64 0 = run.a.frames+off := by
        change source.machine.x 6+off+0 = _
        rw [firstBase]
        bv_omega
      rw [address] at initialized
      have link := related.heap.words off.toNat member (by simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using initialized)
      apply heap_no_stores run source target _ _ related.heap reserved reserved rfl rfl
      change ReturnOrigin run ((Arm64.exec (.memory true .x 30 6 (.offset off)) source.machine).x 30)
        ((Arm64.exec (.memory true .x 30 6 (.offset off)) target.machine).x 30)
      rw [saved_load_value,saved_load_value,firstBase,secondBase]
      simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using link
    | false =>
      let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
      have numeric : 8*slot.val = off.toNat := by dsimp [slot]; omega
      have encoded : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      have words := STune.Split.Control.link_words_store run.a.frames (ReturnOrigin run) source target slot
        firstBase secondBase run.entry.frameNoWrap related.heap.words related.heap.link
      rw [encoded] at words
      have stores : Conformance.stores (.memory false .x 30 6 (.offset off)) source.machine =
          Conformance.stores (.memory false .x 30 6 (.offset off)) target.machine := by
        simp only [Conformance.stores,Arm64.address,show source.machine.readX 6 true = source.machine.x 6 from rfl,
          show target.machine.readX 6 true = target.machine.x 6 from rfl,firstBase,secondBase]
      apply heap_advance run source target (Word.exec (.memory false .x 30 6 (.offset off)) source)
        (Word.exec (.memory false .x 30 6 (.offset off)) target) related.heap rfl rfl
        (reserved source.machine).2.1 (reserved target.machine).2.1 (reserved source.machine).1 (reserved target.machine).1
      · exact saved_store_bytes run source target off member firstBase secondBase related.heap.bytes
      · exact STune.Split.Safety.ghosts_exec source target _ _ related.heap.ghosts stores
      · exact related.heap.link
      · exact words
  · have ordinary : Recipe.reg rt ≠ (30 : Reg) := by
      intro equal
      exact saved (by simpa only [Recipe.reg_toNat,show (30 : Reg).toNat = 30 from rfl] using congrArg BitVec.toNat equal)
    have link : ReturnOrigin run ((Word.exec instruction source).machine.x 30) ((Word.exec instruction target).machine.x 30) := by
      change ReturnOrigin run ((Arm64.exec instruction source.machine).x 30) ((Arm64.exec instruction target.machine).x 30)
      rw [STune.Split.Control.memory_link source.machine load size rt rn mode plain scalar (fun _ => saved),
        STune.Split.Control.memory_link target.machine load size rt rn mode plain scalar (fun _ => saved)]
      exact related.heap.link
    cases load with
    | true => exact heap_no_stores run source target instruction instruction related.heap reserved reserved rfl rfl link
    | false =>
      have needed := memory_payload_live i bound size (Recipe.reg rt) (Recipe.reg rn) mode actual (by simpa only [Recipe.reg_toNat,show (30 : Reg).toNat = 30 from rfl] using saved)
      have payload := SPromote.PureSound.read_input (Local.live i) source.machine target.machine related.values (Recipe.reg rt) needed
      rw [Recipe.read_reg,Recipe.read_reg] at payload
      simp only [Monitor.Primitive,if_neg ordinary] at primitive
      have outside := primitive.2 trivial
      have leftOutside : ∀ address count, (address,count) ∈ Conformance.stores instruction source.machine →
          SPromote.Scope.Outside run.a.frames SPromote.Context.links address count := by
        intro address count stored
        simp only [instruction,Conformance.stores,List.mem_singleton,Prod.mk.injEq] at stored
        obtain ⟨rfl,rfl⟩ := stored
        exact outside
      have rightOutside : ∀ address count, (address,count) ∈ Conformance.stores instruction target.machine →
          SPromote.Scope.Outside run.a.frames SPromote.Context.links address count := by
        intro address count stored
        simp only [instruction,Conformance.stores,List.mem_singleton,Prod.mk.injEq] at stored
        obtain ⟨rfl,rfl⟩ := stored
        rw [←addresses]
        exact outside
      have words : LinkWords run.a.frames (ReturnOrigin run) (Word.exec instruction source) (Word.exec instruction target) := by
        apply STune.Split.Control.link_words_frame _ _ source target _ _ related.heap.words
        · intro off member byte small
          exact STune.Split.Control.link_slot_frame _ source instruction leftOutside off member byte small
        · intro off member byte small
          exact (STune.Split.Control.link_slot_frame _ target instruction rightOutside off member byte small).1
      have stores : Conformance.stores instruction source.machine = Conformance.stores instruction target.machine := by
        simp only [instruction,Conformance.stores,addresses]
      apply heap_advance run source target (Word.exec instruction source) (Word.exec instruction target) related.heap rfl rfl
        (reserved source.machine).2.1 (reserved target.machine).2.1 (reserved source.machine).1 (reserved target.machine).1
      · exact STune.Split.Control.common_store_bytes (readByte run.a) source target size rt rn rt rn mode mode
          plain plain scalar related.heap.bytes addresses payload
      · exact STune.Split.Safety.ghosts_exec source target instruction instruction related.heap.ghosts stores
      · exact link
      · exact words

end SShape.Split.Safety
