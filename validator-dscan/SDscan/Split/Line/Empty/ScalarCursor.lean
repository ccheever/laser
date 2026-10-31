import SDscan.Split.Line.Empty.Host
import SShape.Lookup

/-! [inferred] An unchanged corridor prefix is also an actual prefix of the
independently proved scalar execution. This recovers its protected stores.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use a real predecessor prefix rather than a final refinement as a prefix invariant.
-/
namespace SDscan.Split.Line.Empty
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def scalarCheck (i : Nat) : Bool := if corridor i then decide (codeAt i = some (SShape.Certificate.target i)) else true
theorem scalar_checked : (List.range 1063).all scalarCheck = true := by decide +kernel
theorem scalar_pin (i : Nat) (inside : corridor i) : codeAt i = some (SShape.Certificate.target i) := by
  have bound : i < 1063 := by rcases inside with left | right <;> omega
  have cert := List.all_eq_true.mp scalar_checked i (List.mem_range.mpr bound)
  simpa only [scalarCheck,inside,↓reduceIte,decide_eq_true_eq] using cert

structure ScalarCursor (old : SShape.Run) (headCode : List Instr) (state : FragmentV1Machine.State) where
  remaining : List Instr
  split : old.shaped = headCode++remaining
  atState : state = Word.execute headCode old.target

theorem ScalarCursor.located {old headCode state} (cursor : ScalarCursor old headCode state) :
    Word.Located SShape.shapedImage cursor.remaining state := by
  have located := (SShape.Split.Control.proof old).1
  rw [cursor.split,Word.located_append] at located
  simpa only [←cursor.atState] using located.2

theorem ScalarCursor.returned {old headCode state} (cursor : ScalarCursor old headCode state) :
    (Word.execute cursor.remaining state).machine.pc = old.target.entry.machine.x 30 := by
  have returned := (SShape.Split.Control.proof old).2
  change (Word.execute old.shaped old.target).machine.pc = old.target.entry.machine.x 30 at returned
  rw [cursor.split,Word.execute_append] at returned
  simpa only [←cursor.atState] using returned

theorem scalar_current (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (entry : old.target = Baseline.scalar run)
    (instruction : Instr) (rest : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source)
    (inside : corridor (sourceIndex run source)) (related : Mirror run source scalar)
    (cursor : ScalarCursor old history.headCode scalar) :
    ∃ remaining, cursor.remaining = instruction::remaining := by
  have current := history.position
  cases remainingEq : cursor.remaining with
  | nil =>
    have returned := cursor.returned
    rw [remainingEq] at returned
    have host : old.target.entry.machine.x 30 = run.target.entry.machine.x 30 := by rw [entry,run.entry.canonical]; rfl
    change scalar.machine.pc = old.target.entry.machine.x 30 at returned
    exact False.elim (host_not_index run _ (by omega)
      (host.symm.trans (returned.symm.trans (related.pc.symm.trans current.2.2))))
  | cons actual remaining =>
    have located := cursor.located
    rw [remainingEq] at located
    obtain ⟨i,bound,found,pc⟩ := located.1
    rw [SShape.DecodeFacts.instruction_count] at bound
    have initialInput : scalar.entry.input = run.a := by rw [cursor.atState,Word.execute_entry,entry]; rfl
    rw [initialInput] at pc
    have same := index_unique run.a.imageBase _ i (by omega) (by omega) (current.2.2.symm.trans (related.pc.trans pc))
    subst i
    have pinned := SShape.Lookup.target _ (by omega)
    have instrSame := Option.some.inj (found.symm.trans pinned)
    have sourceSame := Option.some.inj (current.2.1.symm.trans (scalar_pin _ inside))
    exact ⟨remaining,congrArg (fun first => first::remaining) (instrSame.trans sourceSame.symm)⟩

def ScalarCursor.next {old headCode state} (cursor : ScalarCursor old headCode state)
    (instruction : Instr) (rest : List Instr) (split : cursor.remaining = instruction::rest) :
    ScalarCursor old (headCode++[instruction]) (Word.exec instruction state) := {
  remaining := rest
  split := by rw [cursor.split,split]; simp only [List.append_assoc,List.singleton_append]
  atState := by rw [Word.execute_append,←cursor.atState]; rfl }

theorem scalar_store_scope (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (instruction : Instr) (rest : List Instr) (source scalar : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) (inside : corridor (sourceIndex run source))
    (related : Mirror run source scalar) (cursor : ScalarCursor old history.headCode scalar)
    (remaining : List Instr) (split : cursor.remaining = instruction::remaining) : StoreScope run instruction source.machine := by
  intro linkFalse rootFalse address bytes stored
  have current := history.position
  have form := context_form instruction (source_context _ current.1 instruction current.2.1).2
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
          (source_frame_class _ current.1 _ current.2.1) linkFalse rootFalse address bytes stored
      · have baselineSplit : old.shaped = history.headCode++(.memory false size rt rn mode)::remaining := by rw [cursor.split,split]
        have outside := Baseline.store_prefix old history.headCode _ remaining baselineSplit size rt rn mode rfl frame
        rw [input,←cursor.atState] at outside
        have addressSame := memory_addresses allKeys source.machine scalar.machine related.data related.stack false size rt rn mode
          (corridor_facts _ inside _ current.2.1).2.2.2
        change (address,bytes) ∈ [((Arm64.address source.machine rn mode).1,size.bytes)] at stored
        have equal := List.mem_singleton.mp stored
        have addrEq : address = (Arm64.address source.machine rn mode).1 := congrArg Prod.fst equal
        have bytesEq : bytes = size.bytes := congrArg Prod.snd equal
        rw [addrEq,bytesEq,addressSame]
        exact outside

#print axioms scalar_current
#print axioms scalar_store_scope
end SDscan.Split.Line.Empty
