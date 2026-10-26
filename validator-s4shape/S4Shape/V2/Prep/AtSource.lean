import S4Shape.V2.Prep.Source
import Validator.Showcase.LexerLeaf.Scanners.Common

-- @ref LLP 0002.003#118-s4-the-route — infer the actual lookahead scalar from successful frozen preparation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option maxRecDepth 16384

theorem at_argument_of_prepared
    (prepared : prepareCall lexerS3 c [dst] "at" [.buffer "b",.value (.local arg)] = .ok entered) :
    ∃ index : BitVec 64, c.frame.read c.state arg = .ok (.bits .w64 index) := by
  obtain ⟨actual,frame,state,result,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect lexerS3 c entered
    [dst] "at" [.buffer "b",.value (.local arg)] prepared
  have same : actual = LaserFragment.fn_944 := Except.ok.inj (lookup.symm.trans (show lexerS3.function "at" = .ok LaserFragment.fn_944 from rfl))
  subst actual
  have same := Except.ok.inj (allocated.symm.trans (at_allocate c.state))
  cases same
  change (prepareArg c.frame _ (.buffer ⟨"b","u8",false⟩) (.buffer "b") >>= fun middle =>
    prepareArgs c.frame middle [.value "i@698"] [.value (.local arg)]) = .ok result at arguments
  obtain ⟨middle,bufferArg,tail⟩ := bind_ok.mp arguments
  cases Frames.argumentTransfer c.frame _ middle _ _ bufferArg with
  | buffer spec actual buffer source layout writable unreserved unshared unsupplied =>
    change (prepareArg c.frame _ (.value "i@698") (.value (.local arg)) >>= fun after_ =>
      prepareArgs c.frame after_ [] []) = .ok result at tail
    obtain ⟨after_,valueArg,done⟩ := bind_ok.mp tail
    cases Frames.argumentTransfer c.frame _ after_ _ _ valueArg with
    | value name expr value newState unsupplied evaluated written =>
      obtain ⟨binding,found,typed,stateEq⟩ := Statements.write_effect written
      have formal : binding = ⟨⟨"i@698",.int .w64 .unsigned .size,"i@698"⟩,c.state.nextCell,c.state.nextCell⟩ := by
        exact Except.ok.inj found.symm
      subst binding
      cases value with
      | bits width index =>
        cases width <;> try {cases typed}
        exact ⟨index,evaluated⟩
      | bool | lane128 => cases typed

#print axioms at_argument_of_prepared
end S4Shape.Callee
