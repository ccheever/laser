import SDscan.Split.HelperIdent.ContextPairStep

/-! [inferred] Unchanged ALU words preserve the checked contextual pair and
have no memory accesses. The proof uses actual scalar input-dependency laws.
-- @ref LLP 0002.003#34-producers — discharge unchanged contextual arithmetic independently of the changed scan.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem pure_no_stores (i : Instr) (eligible : SPromote.PureSound.supported i = true) (s : Arm64.State) :
    Arm64.Conformance.stores i s = [] := by
  cases i <;> simp_all [SPromote.PureSound.supported,Arm64.Conformance.stores]

theorem pure_no_accesses (i : Instr) (eligible : SPromote.PureSound.supported i = true) (s : Arm64.State) :
    Lower.accesses i s = [] := by
  cases i <;> simp_all [SPromote.PureSound.supported,Lower.accesses]

theorem pure_pc (i : Instr) (eligible : SPromote.PureSound.supported i = true) (s : Arm64.State) :
    (Arm64.exec i s).pc = s.pc+(4#64) := by
  cases i <;> simp_all [SPromote.PureSound.supported,Arm64.exec]

theorem pure_home_definitions (index : Nat) (notGate : gate index = false) (notAt : atCall index = false)
    (eligible : SPromote.PureSound.supported (Typing.instruction index) = true) : homeDefinitions index = [] := by
  unfold homeDefinitions
  simp only [notGate,notAt,Bool.false_eq_true,↓reduceIte]
  cases instr : Typing.instruction index <;> simp_all [SPromote.PureSound.supported]

theorem pure_step (run : Run 0) (index point : Nat) (bound : index < 4359) (reached : (row index).reachable = true)
    (source target : FragmentV1Machine.State) (pair : Pair run index source target)
    (notGate : gate index = false) (notAt : atCall index = false)
    (eligible : SPromote.PureSound.supported (Typing.instruction index) = true)
    (successor : point ∈ (row index).next)
    (pc : (Arm64.exec (Typing.instruction index) source.machine).pc = run.a.imageBase+BitVec.ofNat 64 (4*point)) :
    Pair run point (Word.exec (Typing.instruction index) source) (Word.exec (Typing.instruction index) target) ∧
    Word.Safe [Typing.instruction index] target ∧ Word.Located localImage [Typing.instruction index] target := by
  let i := Typing.instruction index
  have f := facts index bound reached
  obtain ⟨summary,shape⟩ := ordinary_effect index f notGate notAt
  have input := ordinary_inputs run index source target pair f notGate notAt summary shape
  have sourceFrame := SPromote.MemoryFrame.no_stores (fun _ => True) i source (pure_no_stores i eligible source.machine)
  have targetFrame := SPromote.MemoryFrame.no_stores (fun _ => True) i target (pure_no_stores i eligible target.machine)
  have pcSame : (Arm64.exec i source.machine).pc = (Arm64.exec i target.machine).pc := by
    rw [pure_pc i eligible,pure_pc i eligible,pair.sourcePC,pair.targetPC]
  refine ⟨step_pair run index point bound source target pair pc pcSame ?_ ?_ ?_,?_,ordinary_located run index bound reached source target pair⟩
  · exact SPromote.MemoryFrame.pair_frame _ source target _ _ pair.memory
      (fun address _ => sourceFrame address trivial) (fun address _ => targetFrame address trivial)
  · intro q member
    by_cases written : q ∈ summary.definitions
    · exact SPromote.ScalarFrame.output_equal 3238 run.a.frames i summary shape eligible source.machine target.machine input pair.stack q written
    · have old := carried_live index point f successor q member (fun actual => written (definition_subset index notGate notAt summary shape q actual))
      rw [SPromote.ScalarFrame.view_frame _ _ i summary shape eligible source.machine q written,
        SPromote.ScalarFrame.view_frame _ _ i summary shape eligible target.machine q written]
      exact pair.live q old
  · intro offset member
    have old : offset ∈ (row index).homes := carried_home index point f successor offset member (by rw [pure_home_definitions index notGate notAt eligible]; simp)
    have related := pair.homes offset old
    refine ⟨?_,?_⟩
    · change (Arm64.exec i source.machine).mem.readLE _ 8 = (Arm64.exec i target.machine).mem.readLE _ 8
      rw [SPromote.ScalarFrame.pure_memory i source.machine eligible,SPromote.ScalarFrame.pure_memory i target.machine eligible]
      exact related.1
    · intro byte bounded
      rw [(sourceFrame _ trivial).2,(targetFrame _ trivial).2]
      exact related.2 byte bounded
  · refine ⟨?_,trivial⟩
    intro event member
    rw [pure_no_accesses i eligible target.machine] at member
    contradiction

#print axioms pure_step
end SDscan.Split.HelperIdent.Contextual
