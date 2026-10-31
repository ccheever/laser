import SDscan.Split.Quote.OpenQuote

/-! [inferred] Induct directly over actual safe located predecessor prefixes.
The physical instruction is recovered from the checked source intentions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive invariants at reachable source states.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem source_reachable_induction (run : Run 2) (property : FragmentV1Machine.State → Prop)
    (initial : property (sourceInitial run))
    (step : ∀ state i, SourceReachable run state → i < 4359 →
      state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
      Word.Safe [Dead.code i] state → property state → property (Word.exec (Dead.code i) state)) :
    ∀ state, SourceReachable run state → property state := by
  have walk : ∀ (code : List Instr) (state : FragmentV1Machine.State), SourceReachable run state →
      property state → Word.Safe code state → Word.Located sourceImage code state → property (Word.execute code state) := by
    intro code
    induction code with
    | nil => intro state _reached before _safe _located; exact before
    | cons instruction rest ih =>
      intro state reached before safe located
      obtain ⟨i,bound,word,pc⟩ := located.1
      have ib : i < 4359 := by simpa [sourceImage] using bound
      have codeAt : instruction = Dead.code i := by
        change ((List.range 4359).map Dead.code)[i]? = some instruction at word
        simpa [List.getElem?_map,List.getElem?_range,ib] using word.symm
      subst instruction
      have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
      rw [input] at pc
      have nextReached := reached.after run state [Dead.code i] ⟨safe.1,trivial⟩ ⟨located.1,trivial⟩
      exact ih _ nextReached (step state i reached ib pc ⟨safe.1,trivial⟩ before) safe.2 located.2
  intro state reached
  obtain ⟨head,rfl,safe,located⟩ := reached
  exact walk head (sourceInitial run) ⟨[],rfl,trivial,trivial⟩ initial safe located

#print axioms source_reachable_induction
end SDscan.Split.Quote
