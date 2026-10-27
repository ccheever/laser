import SInline.RootPhysicalStages

-- @ref LLP 0002.003#118-s4-the-route — compose the actual trim/position group from the closed helper and shared scalar pieces.
namespace SInline.RootNormal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Physical
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem trim_position_normal (ordered : s.base ≤ physical) (bound : physical ≤ a.n) :
    Normal a RootPhysical.trimPosition trimPosition
      (Ready a s count previous [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)]
        [("next@5638",u64 next),("physical_end@5453",u64 physical)])
      (fun t u => ∃ finish, s.base ≤ finish ∧ finish ≤ physical ∧
        Ready a s count previous
          [("next@5638",u64 next),("end@5725",u64 finish),("pos@5780",u64 s.base),("$initializer72",.bool false)]
          [("next@5638",u64 next),("end@5725",u64 finish),("pos@5780",u64 s.base)] t u) := by
  intro c d ready
  obtain ⟨p,q,trimF,trimV,finish,lower,upper,trimmed⟩ := trim_normal ordered bound
    {c with todo := .stmt RootPhysical.endSetup :: .stmt RootPhysical.posSetup :: c.todo}
    {d with todo := .stmt endSetup :: .stmt posSetup :: d.todo} (ready_stable _ _ _ _ ready)
  obtain ⟨r,v,endF,endV,ended⟩ := end_normal s count next finish
    {p with todo := .stmt RootPhysical.posSetup :: c.todo} {q with todo := .stmt posSetup :: d.todo}
    (ready_stable _ _ _ _ trimmed)
  obtain ⟨t,u,posF,posV,positioned⟩ := position_normal s count next finish
    {r with todo := c.todo} {v with todo := d.todo} (ready_stable _ _ _ _ ended)
  exact ⟨t,u,(trimF.seq endF).seq posF,(trimV.seq endV).seq posV,finish,lower,upper,positioned⟩


#print axioms trim_position_normal
end SInline.RootNormal
