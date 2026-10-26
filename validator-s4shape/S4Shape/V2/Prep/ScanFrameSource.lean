import S4Shape.V2.ScanJoint.SitesTemplate
import S4Shape.Callee.FrozenPrefixes
import S4Shape.V2.Prep.ScanThresholdEntry

-- @ref LLP 0002.003#118-s4-the-route — recover typed scratch-frame arguments from the actual frozen preparation, without a template execution hypothesis.
namespace S4Shape.Callee.ScanTemplateSites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

private theorem read_fresh (c : Config) (arg : Name) (value : Value)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell) :
    c.frame.read (c.state.setCell c.state.nextCell value) arg = c.frame.read c.state arg := by
  unfold Frame.read
  cases hb : c.frame.binding arg with
  | error msg => rfl
  | ok b =>
    have bound := bounds b (Hoare.binding_member hb)
    simp [Bind.bind,Except.bind,State.setCell,show b.cell ≠ c.state.nextCell from by omega]

 theorem arguments_of_prepared
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (prepared : prepareCall lexerS3 c [] "frame" [.buffer "toks",.value (.local arg0),.value (.local arg1)] = .ok entered) :
    ∃ (index : BitVec 64) (depth : BitVec 32),
      c.frame.read c.state arg0 = .ok (.bits .w64 index) ∧
      c.frame.read c.state arg1 = .ok (.bits .w32 depth) := by
  obtain ⟨actual,frame,state,result,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect lexerS3 c entered
    [] "frame" [.buffer "toks",.value (.local arg0),.value (.local arg1)] prepared
  have same : actual = LaserFragment.fn_946 := Except.ok.inj
    (lookup.symm.trans (show lexerS3.function "frame" = .ok LaserFragment.fn_946 from rfl))
  subst actual
  have same := Except.ok.inj (allocated.symm.trans (frame_allocate c.state))
  cases same
  change (prepareArg c.frame _ (.buffer ⟨"toks","Token",true⟩) (.buffer "toks") >>= fun middle =>
    prepareArgs c.frame middle [.value "at@1288",.value "depth@1298"] [.value (.local arg0),.value (.local arg1)]) = .ok result at arguments
  obtain ⟨middle,bufferArg,tail⟩ := bind_ok.mp arguments
  cases Frames.argumentTransfer c.frame _ middle _ _ bufferArg with
  | buffer spec actual buffer source layout writable unreserved unshared unsupplied =>
    change (prepareArg c.frame _ (.value "at@1288") (.value (.local arg0)) >>= fun after_ =>
      prepareArgs c.frame after_ [.value "depth@1298"] [.value (.local arg1)]) = .ok result at tail
    obtain ⟨after_,valueArg,tail⟩ := bind_ok.mp tail
    cases Frames.argumentTransfer c.frame _ after_ _ _ valueArg with
    | value name expr value newState unsupplied evaluated written =>
      obtain ⟨binding,found,typed,stateEq⟩ := Statements.write_effect written
      have formal : binding = ⟨⟨"at@1288",.int .w64 .unsigned .size,"at@1288"⟩,c.state.nextCell,c.state.nextCell⟩ := Except.ok.inj found.symm
      subst binding
      subst newState
      cases value with
      | bool | lane128 => cases typed
      | bits width index =>
        cases width <;> try {cases typed}
        change (prepareArg c.frame _ (.value "depth@1298") (.value (.local arg1)) >>= fun after_ =>
          prepareArgs c.frame after_ [] []) = .ok result at tail
        obtain ⟨last,depthArg,done⟩ := bind_ok.mp tail
        cases Frames.argumentTransfer c.frame _ last _ _ depthArg with
        | value name expr value newState unsupplied evaluatedDepth writtenDepth =>
          obtain ⟨binding,found,typedDepth,stateEqDepth⟩ := Statements.write_effect writtenDepth
          have formal : binding = ⟨⟨"depth@1298",.int .w32 .unsigned .machine,"depth@1298"⟩,c.state.nextCell+1,c.state.nextCell+1⟩ := Except.ok.inj found.symm
          subst binding
          cases value with
          | bool | lane128 => cases typedDepth
          | bits width depth =>
            cases width <;> try {cases typedDepth}
            refine ⟨index,depth,evaluated,?_⟩
            change c.frame.read (c.state.setCell c.state.nextCell (.bits .w64 index)) arg1 = .ok (.bits .w32 depth) at evaluatedDepth
            rw [read_fresh c arg1 _ bounds] at evaluatedDepth
            exact evaluatedDepth

#print axioms arguments_of_prepared
end S4Shape.Callee.ScanTemplateSites
