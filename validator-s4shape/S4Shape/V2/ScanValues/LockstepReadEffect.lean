import Validator.Showcase.FragmentV1Rules.SummaryCalls
import Validator.Showcase.LexerCore.Effects

-- @ref LLP 0002.003#118-s4-the-route — retain the frozen effect surface when a literal read-only path allocates callee cells.
namespace S4Shape.V2.ScanValues.Lockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

theorem effect_of_alloc_read (live : LiveFrame fn c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers)
    (read : Hoare.AllocReadEffect (fn.params.flatMap paramNames) c.frame c.state t.state) :
    Effect fn c t (fun _ => False) := by
  refine ⟨frame,callers,read.grows,read.fresh (fun b hb => (live.bounds b hb).1) live.fresh,
    (fun addr _ => ⟨congrFun read.memory addr,congrFun read.initialized addr⟩),
    (fun addr initialized => by simpa only [read.initialized] using initialized),
    (fun cell bound outside => read.outside cell bound outside),?_,?_⟩
  · intro name member _
    rw [frame]
    exact read.params name member
  · obtain ⟨delta,access,empty⟩ := read.reads
    refine ⟨delta,access,?_⟩
    intro event member written j bound
    have := empty event member written
    omega

#print axioms effect_of_alloc_read
end S4Shape.V2.ScanValues.Lockstep
