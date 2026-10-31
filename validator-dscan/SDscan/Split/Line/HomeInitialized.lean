import SDscan.Split.Line.Source

/-! [inferred] The first encoded instruction initializes the root source
descriptor. Every later prefix retains those initialized bytes, regardless
of the still-open descriptor-value preservation invariant.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive descriptor-read permission from the actual initialization store.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def firstInstruction : Instr := .memory false .x 0 6 (.offset 19616)

theorem first_pin : Arm64.decode ((before 3).words[0]!) = some firstInstruction := by decide +kernel

theorem source_first (run : Run 3) (instruction : Instr)
    (decoded : Arm64.decode ((Reference.state 3 run.a run.target).machine.mem.readLE
      (Reference.state 3 run.a run.target).machine.pc 4) = some instruction) : instruction = firstInstruction := by
  let initial := Reference.state 3 run.a run.target
  have entry := Reference.artifact 3 run.a run.target run.entry
  have size : (before 3).words.length = 6105 := word_count 3
  have pc : initial.machine.pc = run.a.imageBase := by
    have position := entry.pc
    change initial.machine.pc = run.a.imageBase+0 at position
    bv_omega
  have pin := first_pin
  rw [getElem!_pos (before 3).words 0 (by omega)] at pin
  have placed := entry.placed 0 (by omega)
  have fetch : Arm64.decode (initial.machine.mem.readLE initial.machine.pc 4) = some firstInstruction := by
    rw [pc]
    simpa using (congrArg Arm64.decode placed).trans pin
  exact Option.some.inj (decoded.symm.trans fetch)

theorem first_home_initialized (run : Run 3) (i : Nat) (bound : i < 8) :
    (Word.exec firstInstruction (Reference.state 3 run.a run.target)).initialized
      (run.a.frames+19616+BitVec.ofNat 64 i) = true := by
  have base : (Reference.state 3 run.a run.target).machine.readX 6 true = run.a.frames := by
    change run.target.machine.readX 6 true = run.a.frames
    have initial := run.machine.2.2.2.2.2.2.2.2
    change run.target.machine.x 6 = run.a.frames at initial
    simpa +decide [Arm64.State.readX] using initial
  apply Bool.or_eq_true_iff.mpr
  right
  simp only [written,firstInstruction,Arm64.Conformance.stores,List.any_cons,List.any_nil,Bool.or_false]
  change (List.range 8).any (fun k => run.a.frames+19616+BitVec.ofNat 64 i ==
    ((Arm64.address (Reference.state 3 run.a run.target).machine 6 (.offset 19616)).1+BitVec.ofNat 64 k)) = true
  apply List.any_eq_true.mpr
  refine ⟨i,List.mem_range.mpr bound,?_⟩
  simp only [Arm64.address,base,beq_self_eq_true]

theorem descriptor_initialized (run : Run 3) (trace : SourceTrace run) (headCode rest : List Instr)
    (split : trace.code = headCode++rest)
    (pc : (Word.execute headCode (Reference.state 3 run.a run.target)).machine.pc = run.a.imageBase+304) :
    ∀ i, i < 8 → (Word.execute headCode (Reference.state 3 run.a run.target)).initialized
      (run.a.frames+19616+BitVec.ofNat 64 i) = true := by
  have decoded := trace.decoded
  rw [split,Word.decodes_append] at decoded
  cases headCode with
  | nil =>
    have entry := (Reference.artifact 3 run.a run.target run.entry).pc
    change (Reference.state 3 run.a run.target).machine.pc = run.a.imageBase+304 at pc
    change (Reference.state 3 run.a run.target).machine.pc = run.a.imageBase+0 at entry
    bv_omega
  | cons instruction tail =>
    have first := source_first run instruction decoded.1.1
    subst instruction
    intro i bound
    exact Word.execute_initialized tail _ _ (first_home_initialized run i bound)

#print axioms descriptor_initialized
end SDscan.Split.Line
