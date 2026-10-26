import S4Shape.V2.ScanMemory.ReturnBarrier

-- @ref LLP 0002.003#118-s4-the-route — identify a direct frozen call with S3's checked source call using equal restored continuations, without rederiving its contract.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open V2.ScanMemory.ControlOrder
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

theorem normal_segment_unique (first : Segment p stmt c .normal [] t n)
    (second : Segment p stmt c .normal [] u k) : t = u := by
  have sameStack : stack t = stack u := by
    cases first with
    | normal path rest scope =>
      cases second with
      | normal path' rest' scope' => simp only [stack,rest,rest',scope,scope']
  by_cases smaller : n ≤ k
  · have tail := cancel_prefix first.path second.path smaller
    rcases steps_decrease tail with eq|less
    · exact eq.symm
    · rw [sameStack] at less; exact (stack_irrefl _ less).elim
  · have tail := cancel_prefix second.path first.path (by omega)
    rcases steps_decrease tail with eq|less
    · exact eq
    · rw [sameStack] at less; exact (stack_irrefl _ less).elim

#print axioms normal_segment_unique
end S4Shape.V2.RootJoint
