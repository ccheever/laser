import SDscan.Split.Line.MacroBoundary

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose every target instruction and line macro into one actual encoded completion path.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Replay (run : Run 3) (remaining : List Instr) (source target : FragmentV1Machine.State) : Prop :=
  ∃ code, Word.Decodes code target ∧ Word.Safe code target ∧ Word.InCode (after 3).toArtifact code target ∧
    (∀ instruction ∈ code, ReservedInstruction instruction) ∧
    Boundary run 4423 (Word.execute remaining source) (Word.execute code target)

def continuationIndex (run : Run 3) (remaining : List Instr) (source : FragmentV1Machine.State) : Nat :=
  match remaining with | [] => 4423 | _::_ => sourceIndex run source

theorem replay_append (run : Run 3) (oldCode newCode rest : List Instr) (source target : FragmentV1Machine.State)
    (decoded : Word.Decodes newCode target) (safe : Word.Safe newCode target)
    (inCode : Word.InCode (after 3).toArtifact newCode target)
    (reserved : ∀ instruction ∈ newCode, ReservedInstruction instruction)
    (tail : Replay run rest (Word.execute oldCode source) (Word.execute newCode target)) :
    Replay run (oldCode++rest) source target := by
  obtain ⟨code,decodedTail,safeTail,inCodeTail,reservedTail,related⟩ := tail
  refine ⟨newCode++code,Word.decodes_append _ _ _ |>.mpr ⟨decoded,decodedTail⟩,
    Word.safe_append _ _ _ |>.mpr ⟨safe,safeTail⟩,
    Word.inCode_append _ _ _ _ |>.mpr ⟨inCode,inCodeTail⟩,?_,?_⟩
  · intro instruction member
    rcases List.mem_append.mp member with first | later
    · exact reserved instruction first
    · exact reservedTail instruction later
  · simpa only [Word.execute_append] using related

theorem replay_bounded (run : Run 3) (trace : SourceTrace run) (provenance : SourceProvenance run trace) (fuel : Nat) :
    ∀ remaining source target, remaining.length ≤ fuel → History run trace remaining source →
      Boundary run (continuationIndex run remaining source) source target → Replay run remaining source target := by
  induction fuel using Nat.strongRecOn with
  | ind fuel ih =>
    intro remaining source target length history related
    cases remaining with
    | nil => exact ⟨[],trivial,trivial,trivial,(by intro i member; cases member),related⟩
    | cons instruction rest =>
      change Boundary run (sourceIndex run source) source target at related
      by_cases line : sourceIndex run source = 76
      · rw [line] at related
        obtain ⟨oldCode,newCode,tail,final,split,nonempty,decoded,finalEq,safe,inCode,reserved,postPC,after⟩ :=
          boundary_line run trace provenance instruction rest source target history related line
        have afterHistory := history.after oldCode tail split
        have nonemptyTail : tail ≠ [] := by
          intro empty
          have finished := afterHistory.returned
          rw [empty] at finished
          change (Word.execute oldCode source).machine.pc = run.target.entry.machine.x 30 at finished
          exact host_not_index run 84 (by decide) (finished.symm.trans postPC)
        have indexAfter : sourceIndex run (Word.execute oldCode source) = 84 :=
          source_index_pc run _ 84 (by decide) postPC
        have ready : Boundary run (continuationIndex run tail (Word.execute oldCode source))
            (Word.execute oldCode source) final := by
          cases tail with
          | nil => contradiction
          | cons first later =>
            change Boundary run (sourceIndex run (Word.execute oldCode source)) _ _
            rw [indexAfter]
            exact after
        have shorter : tail.length < fuel := by
          have positive : 0 < oldCode.length := List.length_pos_iff.mpr nonempty
          have count := congrArg List.length split
          simp only [List.length_cons,List.length_append] at count length
          omega
        have tailReplay := ih tail.length shorter tail (Word.execute oldCode source) final (Nat.le_refl _) afterHistory ready
        rw [finalEq] at tailReplay
        simpa only [←split] using replay_append run oldCode newCode tail source target decoded safe inCode reserved tailReplay
      · have current := history.position
        have domain := provenance.reads instruction rest source history
        cases rest with
        | nil =>
          have edge := actual_final history
          obtain ⟨decoded,safe,inCode,reserved,after⟩ := boundary_step run trace instruction [] _ 4423 current.1 current.2.1
            line edge source target history related current.2.2 domain
          exact ⟨[instruction],decoded,safe,inCode,(by intro i member; cases List.mem_singleton.mp member; exact reserved),after⟩
        | cons following later =>
          have edge := actual_next history (provenance.returns instruction following later source history)
          obtain ⟨decoded,safe,inCode,reserved,after⟩ := boundary_step run trace instruction (following::later) _ _ current.1 current.2.1
            line edge source target history related current.2.2 domain
          have shorter : (following::later).length < fuel := by simp only [List.length_cons] at length ⊢; omega
          have tailReplay := ih (following::later).length shorter (following::later) (Word.exec instruction source)
            (Word.exec instruction target) (Nat.le_refl _) history.next after
          exact replay_append run [instruction] [instruction] (following::later) source target decoded safe inCode
            (by intro i member; cases List.mem_singleton.mp member; exact reserved) tailReplay

#print axioms replay_bounded
end SDscan.Split.Line
