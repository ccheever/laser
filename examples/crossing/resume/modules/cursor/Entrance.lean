-- @ref LLP 0050.001.008#checking-both-choices
import Embed
import FieldTrace
namespace PCs.Machine
open ArmBlock ArmBlock.ByteAccess
set_option maxHeartbeats 1600000

-- Layout concerns the entry, never a different meaning for x2 in
-- the caller. The register is consumed only while a record is live.
def starts (f : Field) (image body : Words) : Bool :=
  if f.column = 0 then decide (image = body)
  else decide (image.drop 1 = body ∧
      fetch image 0 = some (.act (.add true 2 2 (.imm (4*f.column))))) &&
    embeds body image 1

theorem enter {f : Field} {body image : Words}
    (run : WritesField f body) (ok : starts f image body = true)
    (check : frame.check image = true) : WritesField f image 0 := by
  unfold starts at ok
  by_cases root : f.column = 0
  · rw [ite_eq_left root] at ok
    rw [of_decide_eq_true ok]
    rw [root] at run
    exact run
  rw [ite_eq_right root, Bool.and_eq_true,decide_eq_true_eq] at ok
  refine ⟨check,?_⟩
  intro c d t e s h r args safe backed initial size layout scan
  let z := s.set 2 (X (s.r 2 + 4*f.column))
  have after : Input c d t e z f.column := by
    refine ⟨args.src,args.size,?_,args.cap,args.tab,args.count,args.out,args.empty⟩
    simp [z,State.set,root,args.dst]
  obtain ⟨w,u,steps,post⟩ := run.2 after safe backed initial size layout scan
  have suffix := liftRun ok.2 steps
  exact ⟨w,u,.step ok.1.2 rfl suffix,post⟩

-- A separate, measured control moves the loop head by one word.
-- It is never substituted for the demanded image.
theorem padded {body image : Words} {f : Field}
    (run : WritesField f body 0)
    (ok : fetch image 0 = some (.act .nop)) (same : embeds body image 1 = true)
    (check : frame.check image = true) : WritesField f image 0 := by
  refine ⟨check,?_⟩
  intro c d t e s h r args safe backed initial size layout scan
  obtain ⟨w,u,steps,post⟩ := run.2 args safe backed initial size layout scan
  have suffix := liftRun same steps
  exact ⟨w,u,.step ok rfl suffix,post⟩

-- An identical suffix is necessary but insufficient. Compare the
-- actual relative destination after moving the branch by one word.
example : embeds [0x14000001,0xd65f03c0] [0xd503201f,0x14000001,0xd65f03c0] 1 = true ∧
    embeds [0x14000001,0xd65f03c0] [0xd503201f,0x14000000,0xd65f03c0] 1 = false ∧
    embeds [0x10000000] [0xd503201f,0x10000000] 1 = false ∧
    embeds [0xd61f0000] [0xd503201f,0xd61f0000] 1 = false := by decide +kernel

#print axioms enter
#print axioms padded
end PCs.Machine
