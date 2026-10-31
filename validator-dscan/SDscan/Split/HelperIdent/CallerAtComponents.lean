import SDscan.Split.HelperIdent.CallerCopyValues
import SDscan.Split.HelperIdent.CallerAtInvoke

/-! [inferred] The reloaded cursor components denote exactly the byte-at
index whose returned byte is tested for a letter.
-- @ref LLP 0002.003#34-producers — tie the helper's later cursor to its checked predecessor byte.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

 theorem at_components_aux (run : Run 0) (s copied called done reloaded : FragmentV1Machine.State)
    (copiedEq : Word.execute (callerAtCopies.map SPromote.CopyMachine.Copy.instruction) s = copied)
    (calledEq : Contextual.callerAtEntry copied = called) (doneEq : atFinal called = done)
    (reloadedEq : Word.execute (callerAtReloads.map SPromote.CopyMachine.Copy.instruction) done = reloaded)
    (base : s.machine.x 6 = run.a.frames) (resources : AtResources run.a called)
    (pc : called.machine.pc = called.entry.input.imageBase+(5068#64)) :
    reloaded.machine.x 9 = s.machine.x 9 ∧ reloaded.machine.x 11 = s.machine.x 4 ∧
    reloaded.machine.x 3 = atResult called.machine ∧ atIndex called.machine = s.machine.x 3 := by
  have saved := at_saves_values run s base
  have argument := caller_at_argument run s base
  rw [copiedEq] at saved argument
  have memory : called.machine.mem = copied.machine.mem := by rw [←calledEq]; rfl
  have finalBase : done.machine.x 6 = run.a.frames := by
    rw [←doneEq,atFinal,Word.execute_machine,at_keeps_six]
    exact resources.base
  have reload := at_reload_values run done finalBase
  rw [reloadedEq] at reload
  have first := at_vendor_home run called resources.base pc 8976 (by decide)
  have second := at_vendor_home run called resources.base pc 9000 (by decide)
  have result := (at_homes called.machine (by rw [resources.base]; exact run.entry.frameNoWrap) (at_separate_resource run called resources)).2.1
  rw [←Word.execute_machine] at result
  change (atFinal called).machine.mem.readLE (called.machine.x 6+(2288#64)) 8 = atResult called.machine at result
  rw [doneEq] at first second
  rw [doneEq,resources.base] at result
  refine ⟨reload.1.trans (first.trans ?_),reload.2.1.trans (second.trans ?_),reload.2.2.trans result,?_⟩
  · rw [memory]; exact saved.1
  · rw [memory]; exact saved.2
  · unfold atIndex
    rw [resources.base,memory]
    exact argument

#print axioms at_components_aux
end SDscan.Split.HelperIdent
