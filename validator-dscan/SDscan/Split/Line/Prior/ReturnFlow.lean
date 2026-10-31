import SDscan.Split.Line.Prior.ReturnStep

-- @ref LLP 0002.003#34-producers — derive refined return edges from actual saved LR values, conditional only on saved-slot store framing.
namespace SDscan.Split.Line.Prior.Returns
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem Known.origin {run mask value} (known : Known run mask value) :
    ReturnOrigin run.a.imageBase (run.target.entry.machine.x 30) value := by
  rcases known with ⟨_bit,equal⟩ | ⟨call,member,_bit,equal⟩
  · exact Or.inl equal
  · exact Or.inr ⟨call,member,equal⟩

theorem returns_at {run trace instruction rest source} (held : At run (sourceIndex run source) source)
    (history : History run trace (instruction::rest) source) : ReturnsAt run instruction source.machine := by
  intro rn returned actual
  have register := source_return_register _ history.position.1 instruction history.position.2.1
  rw [actual] at register
  have same : rn = 30 := of_decide_eq_true register
  subst rn
  simpa +decide [State.readX] using held.register.origin

theorem ordinary_next (i : Nat) (instruction : Instr) (ordinary : ∀ rn ret, instruction ≠ .branchReg rn ret) :
    outgoing i instruction = successors demandData.calls i instruction := by
  cases instruction <;> first | rfl | exact False.elim (ordinary _ _ rfl)

theorem actual_edge (run : Run 3) (trace : SourceTrace run) (instruction following : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::following::rest) source)
    (held : At run (sourceIndex run source) source) :
    sourceIndex run (Word.exec instruction source) ∈ outgoing (sourceIndex run source) instruction := by
  by_cases indirect : ∃ rn returned, instruction = .branchReg rn returned
  · obtain ⟨rn,returned,rfl⟩ := indirect
    have register := source_return_register _ history.position.1 (.branchReg rn returned) history.position.2.1
    have same : rn = 30 := of_decide_eq_true register
    subst rn
    have pc : (Word.exec (.branchReg 30 returned) source).machine.pc = source.machine.x 30 := by
      simp +decide [Word.exec,Arm64.exec,State.readX]
    have nextPC := history.next.position
    rcases held.register with ⟨_bit,host⟩ | ⟨call,member,bit,position⟩
    · exact False.elim (host_not_index run _ (by omega) (host.symm.trans (pc.symm.trans nextPC.2.2)))
    · have equal := index_unique run.a.imageBase _ (call+1) (by omega) (call_bound call member)
        (nextPC.2.2.symm.trans (pc.trans position))
      rw [equal]
      unfold outgoing next
      apply List.mem_append_right
      apply List.mem_filterMap.mpr
      exact ⟨call,member,by rw [bit]; rfl⟩
  · rw [ordinary_next _ instruction (by intro rn ret same; exact indirect ⟨rn,ret,same⟩)]
    exact actual_next history (returns_at held history)

theorem monitored_tail (run : Run 3) (trace : SourceTrace run) (scope : SourceLinkScope run trace)
    (remaining : List Instr) (source : FragmentV1Machine.State) (history : History run trace remaining source)
    (held : At run (sourceIndex run source) source) :
    ∀ head instruction rest, remaining = head++instruction::rest →
      let final := Word.execute head source
      At run (sourceIndex run final) final := by
  induction remaining generalizing source with
  | nil => intro head instruction rest split; cases head <;> simp at split
  | cons first tail ih =>
    intro head instruction rest split
    cases head with
    | nil => exact held
    | cons actual later =>
      have equal := List.cons.inj split
      have same := equal.1
      subst actual
      cases tail with
      | nil => cases later <;> simp at equal
      | cons following others =>
        have edge := actual_edge run trace first following others source history held
        have after := step run trace first (following::others) source history _ edge held
          (scope first (following::others) source history)
        exact ih (Word.exec first source) history.next after later instruction rest equal.2

theorem source_at (run : Run 3) (trace : SourceTrace run) (scope : SourceLinkScope run trace)
    (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) : At run (sourceIndex run source) source := by
  have held : At run (sourceIndex run (Reference.state 3 run.a run.target)) (Reference.state 3 run.a run.target) := by
    rw [initial_index]
    exact initial run
  have after := monitored_tail run trace scope trace.code _ (initial_history run trace) held
    history.headCode instruction rest history.split
  simpa only [←history.atState] using after

theorem old_inline_unreachable (run : Run 3) (trace : SourceTrace run) (scope : SourceLinkScope run trace)
    (instruction : Instr) (rest : List Instr) (source : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source) : sourceIndex run source ≠ 3407 := by
  intro same
  have known := (source_at run trace scope instruction rest source history).register.nonzero
  rw [same] at known
  exact known (by decide +kernel)

#print axioms old_inline_unreachable
#print axioms source_at
end SDscan.Split.Line.Prior.Returns
