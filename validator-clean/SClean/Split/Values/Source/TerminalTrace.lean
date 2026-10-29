/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/TerminalTrace.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.TerminalStep
import SPromote.SourceRuntime

/-!
[inferred] Every actually decoded terminal prefix has public scope. Static
copy flow retains the host link; a RET cannot continue inside the source image.
-- @ref LLP 0002.003#118-s4-the-route — prove terminal scope over the actual completed source run.
-/
namespace SClean.Split.Values.Source.TerminalTrace
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem scope (frame code host : Addr) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (index : Nat) (lower : 1578 ≤ index) (upper : index ≤ 1599)
    (runtime : SourceRuntime.Valid code host source) (nowrap : frame.toNat+25904 ≤ 2^64)
    (base : source.machine.x 6 = frame) (pc : source.machine.pc = (code+72)+BitVec.ofNat 64 (4*index))
    (origins : Links.Holds (Links.sourceValue (code+72) host) frame (Links.atRow 0 index) source.machine)
    (decoded : Word.Decodes instructions source) (safe : Word.Safe instructions source)
    (inCode : Word.InCode SInline.inlineRecipeImage.toArtifact instructions source)
    (returned : (Word.execute instructions source).machine.pc = host) : PublicScope.Path frame code instructions source := by
  induction instructions generalizing source index with
  | nil => exact False.elim (runtime.hostNotCode index (by omega) (returned.symm.trans pc))
  | cons instruction rest ih =>
    have bound : index < 8967 := by omega
    have current := SourceExecution.current source code index instruction bound runtime.entryCode pc runtime.placed decoded.1
    have free := TerminalStep.free index lower upper
    have single : [instruction].all EntryScope.free = true := by
      simpa only [List.all_cons,List.all_nil,Bool.and_true,current] using free
    refine ⟨(EntryScope.free_path frame code [instruction] source single).1,?_⟩
    by_cases last : index = 1599
    · subst index
      have link := origins 30 0 TerminalFacts.last_origin
      have lr : source.machine.x 30 = host := link
      have actual : instruction = .branchReg 30 true := current.symm.trans TerminalFacts.last_code
      have exitPC : (Word.exec instruction source).machine.pc = host := by
        rw [actual]
        change source.machine.readX 30 = host
        simpa only [show (30 : Arm64.Reg) = Recipe.reg (30 : Fin 31) from rfl,Recipe.read_reg] using lr
      cases rest with
      | nil => trivial
      | cons next tail =>
        have inside := inCode.2.1.2.1
        rw [exitPC] at inside
        have entryCode : (Word.exec instruction source).entry.input.imageBase = code+72 := runtime.entryCode
        rw [entryCode] at inside
        exact False.elim (runtime.hostOutside inside)
    · have next := TerminalStep.next frame code host index source lower (by omega) base nowrap pc origins
      rw [current] at next
      exact ih (Word.exec instruction source) (index+1) (by omega) (by omega)
        (SourceRuntime.after code host source instruction runtime safe.1) next.2.1 next.1 next.2.2 decoded.2 safe.2 inCode.2 returned

#print axioms scope
end SClean.Split.Values.Source.TerminalTrace
