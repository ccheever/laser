import S4Shape.V2.Prep.AtSource
import S4Shape.V2.Prep.PunctEntry

-- @ref LLP 0002.003#118-s4-the-route — recover both punctuation byte snapshots from actual successful source preparation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option maxRecDepth 16384

private theorem read_fresh (c : Config) (arg : Name) (value : Value)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell) :
    c.frame.read (c.state.setCell c.state.nextCell value) arg = c.frame.read c.state arg := by
  unfold Frame.read
  cases hb : c.frame.binding arg with
  | error msg => rfl
  | ok b =>
    have bound := bounds b (Hoare.binding_member hb)
    simp [Bind.bind,Except.bind,State.setCell,show b.cell ≠ c.state.nextCell from by omega]

private theorem accepts_byte (typed : (Ty.int .w8 .unsigned .machine).accepts value = true) :
    ∃ bits : BitVec 8, value = .bits .w8 bits := by
  cases value with
  | bits width bits => cases width <;> try {cases typed}; exact ⟨bits,rfl⟩
  | bool | lane128 => cases typed

theorem punct_arguments_of_prepared
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (prepared : prepareCall lexerS3 c [dst] "punct" [.value (.local arg0),.value (.local arg1)] = .ok entered) :
    ∃ left right : BitVec 8, c.frame.read c.state arg0 = .ok (.bits .w8 left) ∧
      c.frame.read c.state arg1 = .ok (.bits .w8 right) := by
  obtain ⟨actual,frame,state,result,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect lexerS3 c entered
    [dst] "punct" [.value (.local arg0),.value (.local arg1)] prepared
  have same : actual = LaserFragment.fn_951 := Except.ok.inj (lookup.symm.trans punct_lookup)
  subst actual
  have allocation := Hoare.CoreRules.allocate_frame_from_zero (bindings := Hoare.CoreRules.indexedBindings LaserFragment.fn_951.locals) LaserFragment.fn_951 c.state
    (by decide +kernel) (by decide +kernel) (by decide +kernel) (by decide +kernel)
  have same := Except.ok.inj (allocated.symm.trans allocation)
  cases same
  change (prepareArg c.frame _ (.value "c@5734") (.value (.local arg0)) >>= fun middle =>
    prepareArgs c.frame middle [.value "next@5741"] [.value (.local arg1)]) = .ok result at arguments
  obtain ⟨middle,firstArg,tail⟩ := bind_ok.mp arguments
  cases Frames.argumentTransfer c.frame _ middle _ _ firstArg with
  | value name expr value newState unsupplied evaluated written =>
    obtain ⟨binding,found,typed,stateEq⟩ := Statements.write_effect written
    have formal : binding = ⟨⟨"c@5734",.int .w8 .unsigned .machine,"c@5734"⟩,c.state.nextCell,c.state.nextCell⟩ := Except.ok.inj found.symm
    subst binding
    obtain ⟨left,rfl⟩ := accepts_byte typed
    subst newState
    change (prepareArg c.frame _ (.value "next@5741") (.value (.local arg1)) >>= fun after_ =>
      prepareArgs c.frame after_ [] []) = .ok result at tail
    obtain ⟨after_,secondArg,done⟩ := bind_ok.mp tail
    cases Frames.argumentTransfer c.frame _ after_ _ _ secondArg with
    | value name expr value newState unsupplied evaluated1 written1 =>
      obtain ⟨binding,found,typed,stateEq⟩ := Statements.write_effect written1
      have formal : binding = ⟨⟨"next@5741",.int .w8 .unsigned .machine,"next@5741"⟩,c.state.nextCell+1,c.state.nextCell+1⟩ := Except.ok.inj found.symm
      subst binding
      obtain ⟨right,rfl⟩ := accepts_byte typed
      refine ⟨left,right,evaluated,?_⟩
      change c.frame.read (c.state.setCell c.state.nextCell (.bits .w8 left)) arg1 = .ok (.bits .w8 right) at evaluated1
      rw [read_fresh c arg1 _ bounds] at evaluated1
      exact evaluated1

#print axioms punct_arguments_of_prepared
end S4Shape.Callee
