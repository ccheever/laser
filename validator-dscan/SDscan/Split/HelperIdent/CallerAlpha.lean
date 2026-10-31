import SDscan.Split.HelperIdent.GateMeta
import SDscan.Split.HelperIdent.CallerLocated

/-! [inferred] Both callers take the same total letter-classifier path and
retain every register needed at either vendor continuation.
-- @ref LLP 0002.003#34-producers — match the actual predecessor letter test.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values.MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def callerAlphaCode (s : Arm64.State) := instructions (Alpha.gatePlan (choose (s.x 3)))
def callerLetter (s : Arm64.State) : Bool := Alpha.letterBand (choose (s.x 3))
def callerAlphaPoint (s : Arm64.State) : Nat := if callerLetter s then 2199 else 2195

structure CallerAlphaResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State) (rest : List Instr) : Prop where
  split : code = callerAlphaCode source.machine++rest
  sourceTail : Tail run rest (Word.execute (callerAlphaCode source.machine) source)
  sourceLocated : Word.Located SShape.shapedImage (callerAlphaCode source.machine) source
  targetLocated : Word.Located localImage (callerAlphaCode source.machine) target
  targetSafe : Word.Safe (callerAlphaCode source.machine) target
  paired : GateMeta run (Word.execute (callerAlphaCode source.machine) source) (Word.execute (callerAlphaCode source.machine) target)
  roots : RootsEqual run.a (Word.execute (callerAlphaCode source.machine) source) (Word.execute (callerAlphaCode source.machine) target)
  sourcePC : (Word.execute (callerAlphaCode source.machine) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*callerAlphaPoint source.machine)
  targetPC : (Word.execute (callerAlphaCode source.machine) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*callerAlphaPoint source.machine)

 theorem caller_alpha (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source) (roots : RootsEqual run.a source target)
    (value : source.machine.x 3 = target.machine.x 3)
    (sourcePC : source.machine.pc = run.a.imageBase+(8712#64)) (targetPC : target.machine.pc = run.a.imageBase+(8712#64)) :
    ∃ rest, CallerAlphaResult run code source target rest := by
  let band := choose (source.machine.x 3)
  have bound : band < 9 := choose_bound _
  have leftPC : source.machine.pc = source.entry.input.imageBase+(8712#64) := by rw [paired.sourceInput run source target]; exact sourcePC
  have rightPC : target.machine.pc = target.entry.input.imageBase+(8712#64) := by rw [paired.targetInput run source target]; exact targetPC
  have leftSummary := Alpha.gate_summary band bound source.machine source.entry.input.imageBase leftPC (choose_guard _)
  have rightSummary := Alpha.gate_summary band bound target.machine target.entry.input.imageBase rightPC (by rw [←value]; exact choose_guard _)
  have ll := Alpha.source_located _ (Alpha.gate_valid ⟨band,bound⟩) source _ leftSummary.1
  have rl := gate_target_located ⟨band,bound⟩ target rightSummary.1
  obtain ⟨rest,split,next,_⟩ := Tail.consume run code (callerAlphaCode source.machine) source tail ll.1
  have frame := gate_frame ⟨band,bound⟩
  have memory := readonly_pair run.a _ source target frame.1 paired.memory
  have safeCheck : ∀ b : Fin 9, (instructions (Alpha.gatePlan b.val)).all noAccess = true := by decide +kernel
  refine ⟨rest,split,next,ll.1,rl.1,noAccess_safe _ (safeCheck ⟨band,bound⟩) target,
    paired.after run source target _ _ ll.1 rl.1 memory,roots_kept run.a _ source target roots frame.2,?_,?_⟩
  · rw [paired.sourceInput run source target] at ll
    exact ll.2
  · rw [paired.targetInput run source target] at rl
    exact rl.2

#print axioms caller_alpha
end SDscan.Split.HelperIdent.Contextual
