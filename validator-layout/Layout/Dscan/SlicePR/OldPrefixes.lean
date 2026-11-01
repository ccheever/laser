import Layout.Dscan.Slices
import Layout.Dscan.SlicePR.LineReplay

/-! [inferred] Read and return policy on the exact supplied image-4 prefixes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — deterministic replay transfers the retained monitor to every admitted completion.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem old_completed_policy {c : Candidate} {e : Entry c} (p : Pairing e) :
    SDscan.Split.Bridge.PrefixPolicy oldImage p.initial (JointGuard p.a) := by
  have first := SDscan.Split.refines_of_transfer 0 SShape.lexer_shaped_refines
    SDscan.Split.HelperIdent.proof
  have second := SDscan.Split.refines_of_transfer 1 first SDscan.Split.Bridge.inline_ident_row
  have third := SDscan.Split.refines_of_transfer 2 second SDscan.Split.Bridge.quote_row
  obtain ⟨run,input,_memory,target,_rest⟩ := SDscan.SourceWitness.paired 3 third
    p.a p.memory p.initial p.contract p.machine p.artifact
  obtain ⟨code,decoded,_safe,inCode,held,returned⟩ := LineReads.completed_path run
  rw [target] at decoded inCode returned
  rw [input,target] at held
  apply SDscan.Split.Bridge.prefix_policy oldImage p.initial (JointGuard p.a)
    code decoded inCode held returned
  have snapshot : p.initial.entry.machine = p.initial.machine := by rw [p.artifact.canonical]; rfl
  have admitted : p.initial.entry.input = p.a := by rw [p.artifact.canonical]; rfl
  simpa only [snapshot,admitted] using p.artifact.returnOutside

/-- [inferred] Read and return policy on the exact prefix supplied by the frozen statement, even
if its completed old execution used a different source witness or fuel. -/
theorem prefix_joint_guard {c : Candidate} {e : Entry c} (p : Pairing e)
    (run : OldExecution p) (k : Nat) (small : k < run.fuel) (state : MState) (instruction : Instr)
    (reached : FragmentV1Machine.run k p.initial = some state)
    (decoded : decode (state.machine.mem.readLE state.machine.pc 4) = some instruction) :
    JointGuard p.a instruction state := by
  obtain ⟨head,length,headDecoded,executed⟩ := SPromote.SourceExecution.path k p.initial state reached
  have headFetched : FetchedPCsValid oldImage.words oldImage.codeBitmap head.length p.initial := by
    intro j bound s ran
    exact run.fetched j (by omega) s ran
  have headCode := SClean.ExecutablePath.in_code oldImage head p.initial headDecoded headFetched
  have current := run.fetched k small state.machine (by
    rw [←FragmentV1Machine.run_projection,reached]
    rfl)
  have code : CodePC oldImage.words oldImage.codeBitmap state.entry.input.imageBase state.machine.pc := by
    rw [Word.run_entry reached]
    exact current
  have policy := old_completed_policy p
  have result := policy head instruction headDecoded headCode
    (by rw [executed]; exact decoded) (by rw [executed]; exact code)
  rw [executed] at result
  exact result


#print axioms old_completed_policy
#print axioms prefix_joint_guard
end Layout.Dscan.SlicePR
