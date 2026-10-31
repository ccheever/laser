import SDscan.Split.Line.Prior.Keys
import SDscan.Split.Line.Empty.ScalarCursor

/-! [inferred] Mirror unchanged source instructions against actual scalar
prefixes. Only prior identifier/quote replacement words interrupt this bridge.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain prefix memory provenance through every common word.
-/
namespace SDscan.Split.Line.Prior
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def frameLinkRead : Instr → Bool
  | .memory true _ 30 rn _ => decide (rn = 6)
  | _ => true
def Common (i : Nat) : Prop := i < 4359 ∧ codeAt i = some (SShape.Certificate.target i) ∧
  frameLinkRead (SShape.Certificate.target i) = true
instance (i : Nat) : Decidable (Common i) := inferInstanceAs (Decidable (_ ∧ _ ∧ _))

structure Mirror (run : Run 3) (source scalar : FragmentV1Machine.State) : Prop where
  data : Agree Empty.allKeys source.machine scalar.machine
  stack : source.machine.sp = scalar.machine.sp
  pc : source.machine.pc = scalar.machine.pc
  bytes : BytesEqual (Retained run) source.machine.mem scalar.machine.mem

theorem initial_mirror (run : Run 3) : Mirror run (Reference.state 3 run.a run.target) (Baseline.scalar run) :=
  ⟨⟨fun _ _ => rfl,fun _ => rfl,fun _ _ => rfl⟩,rfl,rfl,initial_retained run⟩

theorem current (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (entry : old.target = Baseline.scalar run)
    (instruction : Instr) (rest : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source)
    (common : Common (sourceIndex run source)) (related : Mirror run source scalar)
    (cursor : Empty.ScalarCursor old history.headCode scalar) :
    ∃ remaining, cursor.remaining = instruction::remaining := by
  have position := history.position
  cases remainingEq : cursor.remaining with
  | nil =>
    have returned := cursor.returned
    rw [remainingEq] at returned
    have host : old.target.entry.machine.x 30 = run.target.entry.machine.x 30 := by rw [entry,run.entry.canonical]; rfl
    change scalar.machine.pc = old.target.entry.machine.x 30 at returned
    exact False.elim (host_not_index run _ (by omega)
      (host.symm.trans (returned.symm.trans (related.pc.symm.trans position.2.2))))
  | cons actual remaining =>
    have located := cursor.located
    rw [remainingEq] at located
    obtain ⟨i,bound,found,pc⟩ := located.1
    rw [SShape.DecodeFacts.instruction_count] at bound
    have initialInput : scalar.entry.input = run.a := by rw [cursor.atState,Word.execute_entry,entry]; rfl
    rw [initialInput] at pc
    have same := index_unique run.a.imageBase _ i (by omega) (by omega) (position.2.2.symm.trans (related.pc.trans pc))
    subst i
    have pinned := SShape.Lookup.target _ common.1
    have instrSame := Option.some.inj (found.symm.trans pinned)
    have sourceSame := Option.some.inj (position.2.1.symm.trans common.2.1)
    exact ⟨remaining,congrArg (fun first => first::remaining) (instrSame.trans sourceSame.symm)⟩

theorem link_read_base (i : Nat) (common : Common i) (size : Size) (rn : Reg) (mode : Address)
    (actual : codeAt i = some (.memory true size 30 rn mode)) : rn = 6 := by
  have cert := common.2.2
  have same := Option.some.inj (common.2.1.symm.trans actual)
  rw [same] at cert
  exact of_decide_eq_true cert

theorem read (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (instruction : Instr) (rest : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) (common : Common (sourceIndex run source))
    (related : Mirror run source scalar) (cursor : Empty.ScalarCursor old history.headCode scalar)
    (remaining : List Instr) (split : cursor.remaining = instruction::remaining) :
    ∀ size rt rn mode, instruction = .memory true size rt rn mode →
      source.machine.mem.readLE (Arm64.address source.machine rn mode).1 size.bytes =
      scalar.machine.mem.readLE (Arm64.address scalar.machine rn mode).1 size.bytes := by
  intro size rt rn mode actual
  have position := history.position
  have inputs := Prior.inputs _ position.1 instruction position.2.1
  have address := memory_addresses Empty.allKeys source.machine scalar.machine related.data related.stack true size rt rn mode
    (by simpa only [actual] using inputs)
  have baselineSplit : old.shaped = history.headCode++instruction::remaining := by rw [cursor.split,split]
  rw [←address]
  apply read_equal
  intro byte small
  apply related.bytes
  by_cases link : rt.toNat = 30
  · have rtSame : rt = 30 := BitVec.eq_of_toNat_eq link
    subst rt
    have rnSame := link_read_base _ common size rn mode (position.2.1.trans (congrArg some actual))
    subst rn
    exact Or.inl (Empty.frame_domain run source history.facts.base size 30 mode
      (by rw [←actual]; exact source_frame_class _ position.1 instruction position.2.1) byte small)
  · have domain := Baseline.read_prefix old history.headCode instruction remaining baselineSplit
      true size rt rn mode actual link byte small
    rw [input,←cursor.atState,←address] at domain
    exact Or.inr domain

theorem step (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (instruction : Instr) (rest : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) (common : Common (sourceIndex run source))
    (related : Mirror run source scalar) (cursor : Empty.ScalarCursor old history.headCode scalar)
    (remaining : List Instr) (split : cursor.remaining = instruction::remaining) :
    Mirror run (Word.exec instruction source) (Word.exec instruction scalar) := by
  have position := history.position
  have form := context_form instruction (source_context _ position.1 instruction position.2.1).2
  have shape := context_data_shape instruction form
  have inputs := Prior.inputs _ position.1 instruction position.2.1
  have reserved := source_reserved _ position.1 instruction position.2.1
  refine ⟨context_agree instruction form Empty.allKeys Empty.allKeys source.machine scalar.machine related.data related.pc
    related.stack inputs (fun _ member _ => member) (read run trace old input instruction rest source scalar history common related cursor remaining split),
    (reserved source.machine).1.trans (related.stack.trans (reserved scalar.machine).1.symm),
    context_pc instruction Empty.allKeys source.machine scalar.machine related.data related.pc related.stack inputs,?_⟩
  change BytesEqual (Retained run) (Arm64.exec instruction source.machine).mem (Arm64.exec instruction scalar.machine).mem
  cases shape with
  | free _ checked =>
    rw [no_stores_memory instruction source.machine (data_free_effects instruction checked source.machine).2,
      no_stores_memory instruction scalar.machine (data_free_effects instruction checked scalar.machine).2]
    exact related.bytes
  | memory load size rt rn mode plain =>
    apply memory_bytes (Retained run) source.machine scalar.machine load size rt rn mode plain
      (memory_addresses Empty.allKeys source.machine scalar.machine related.data related.stack load size rt rn mode inputs) related.bytes
    intro store
    subst load
    exact store_payload Empty.allKeys source.machine scalar.machine related.data related.stack size rt rn mode inputs

theorem read_domain (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (instruction : Instr) (rest : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) (common : Common (sourceIndex run source))
    (related : Mirror run source scalar) (cursor : Empty.ScalarCursor old history.headCode scalar)
    (remaining : List Instr) (split : cursor.remaining = instruction::remaining) : ReadDomain run instruction source.machine := by
  intro size rt rn mode actual
  have position := history.position
  by_cases link : rt.toNat = 30
  · have rtSame : rt = 30 := BitVec.eq_of_toNat_eq link
    subst rt
    have rnSame := link_read_base _ common size rn mode (position.2.1.trans (congrArg some actual))
    subst rn
    exact frame_read_domain run source history.facts.base size 30 mode
      (by rw [←actual]; exact source_frame_class _ position.1 instruction position.2.1)
  · have baselineSplit : old.shaped = history.headCode++instruction::remaining := by rw [cursor.split,split]
    have address := memory_addresses Empty.allKeys source.machine scalar.machine related.data related.stack true size rt rn mode
      (by simpa only [actual] using Prior.inputs _ position.1 instruction position.2.1)
    intro byte small
    have domain := Baseline.read_prefix old history.headCode instruction remaining baselineSplit
      true size rt rn mode actual link byte small
    rw [input,←cursor.atState,←address] at domain
    exact Baseline.domain_shared run _ domain

theorem store_scope (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (instruction : Instr) (rest : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source)
    (related : Mirror run source scalar) (cursor : Empty.ScalarCursor old history.headCode scalar)
    (remaining : List Instr) (split : cursor.remaining = instruction::remaining) : StoreScope run instruction source.machine := by
  intro linkFalse rootFalse address bytes stored
  have position := history.position
  have form := context_form instruction (source_context _ position.1 instruction position.2.1).2
  have shape := context_data_shape instruction form
  cases shape with
  | free _ checked => rw [(data_free_effects instruction checked source.machine).2] at stored; contradiction
  | memory load size rt rn mode plain =>
    cases load with
    | true => contradiction
    | false =>
      by_cases frame : rn = 6
      · subst rn
        exact frame_store_scope run source history.facts.base size rt mode
          (source_frame_class _ position.1 _ position.2.1) linkFalse rootFalse address bytes stored
      · have baselineSplit : old.shaped = history.headCode++(.memory false size rt rn mode)::remaining := by rw [cursor.split,split]
        have outside := Baseline.store_prefix old history.headCode _ remaining baselineSplit size rt rn mode rfl frame
        rw [input,←cursor.atState] at outside
        have addressSame := memory_addresses Empty.allKeys source.machine scalar.machine related.data related.stack false size rt rn mode
          (Prior.inputs _ position.1 _ position.2.1)
        change (address,bytes) ∈ [((Arm64.address source.machine rn mode).1,size.bytes)] at stored
        have equal := List.mem_singleton.mp stored
        have addrEq : address = (Arm64.address source.machine rn mode).1 := congrArg Prod.fst equal
        have bytesEq : bytes = size.bytes := congrArg Prod.snd equal
        rw [addrEq,bytesEq,addressSame]
        exact outside

#print axioms step
#print axioms read_domain
#print axioms store_scope
end SDscan.Split.Line.Prior
