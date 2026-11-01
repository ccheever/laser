import Layout.Dscan.SlicePR.LineNative
import Layout.Dscan.SlicePR.QuoteReplay
import SDscan.Split.Bridge.Headline

/-! [inferred] Retain read and return monitors through the final Line replay.
The stronger stage-3 monitor supplies inherited reads; native Line paths
retain their source/descriptor ranges at every interior.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual prefix read policy through image 4.
-/
namespace Layout.Dscan.SlicePR.LineReads
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_guard (run : Run 3) (trace : SourceTrace run) (instruction : Instr)
    (rest : List Instr) (state : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) state) : ReadGuard run.a instruction state := by
  have admitted := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine 3 run.a run.memory run.target run.machine
  have entry := Reference.artifact 3 run.a run.target run.entry
  have policyAt := QuoteReads.prefix_reads run.a (Reference.state 3 run.a run.target).machine.mem
    (Reference.state 3 run.a run.target) admitted machine entry
  have decoded := trace.decoded
  have inCode := trace.inCode
  rw [history.split,Word.decodes_append] at decoded
  rw [history.split,Word.inCode_append] at inCode
  have currentDecoded := history.decoded.1
  have currentCode := history.inCode.1
  rw [history.atState] at currentDecoded currentCode ⊢
  exact policyAt history.headCode instruction decoded.1 inCode.1 currentDecoded currentCode

theorem ordinary_guard (run : Run 3) (trace : SourceTrace run) (instruction : Instr)
    (rest : List Instr) (index : Nat) (bound : index < 4423)
    (actual : codeAt index = some instruction) (source target : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source)
    (related : Boundary run index source target) : ReadGuard run.a instruction target := by
  have inputs := demand_inputs index bound instruction actual
  intro size rt rn mode memory ordinary byte small
  have addresses := memory_addresses (live index) source.machine target.machine related.data related.heap.stack
    true size rt rn mode (by simpa only [memory] using inputs)
  rw [←addresses,←related.pc]
  exact source_guard run trace instruction rest source history size rt rn mode memory ordinary byte small

theorem returns_guard (run : Run 3) (instruction : Instr) (source target : FragmentV1Machine.State)
    (origins : ReturnsAt run instruction source.machine)
    (samePC : (Word.exec instruction source).machine.pc = (Word.exec instruction target).machine.pc) :
    ReturnGuard run.a instruction target := by
  intro index member rn returned actual same
  have excluded := origin_not_critical run _ index member (origins rn returned actual)
  apply excluded
  rw [←samePC] at same
  subst instruction
  exact same

def Replay (run : Run 3) (remaining : List Instr) (source target : FragmentV1Machine.State) : Prop :=
  ∃ code, Word.Decodes code target ∧ Word.Safe code target ∧ Word.InCode (after 3).toArtifact code target ∧
    (∀ instruction ∈ code, ReservedInstruction instruction) ∧
    SDscan.Split.Bridge.PolicyPath (JointGuard run.a) code target ∧
    Boundary run 4423 (Word.execute remaining source) (Word.execute code target)

def continuationIndex (run : Run 3) (remaining : List Instr) (source : FragmentV1Machine.State) : Nat :=
  match remaining with | [] => 4423 | _::_ => sourceIndex run source

theorem replay_append (run : Run 3) (oldCode newCode rest : List Instr) (source target : FragmentV1Machine.State)
    (decoded : Word.Decodes newCode target) (safe : Word.Safe newCode target)
    (inCode : Word.InCode (after 3).toArtifact newCode target)
    (reserved : ∀ instruction ∈ newCode, ReservedInstruction instruction)
    (policy : SDscan.Split.Bridge.PolicyPath (JointGuard run.a) newCode target)
    (tail : Replay run rest (Word.execute oldCode source) (Word.execute newCode target)) :
    Replay run (oldCode++rest) source target := by
  obtain ⟨code,decodedTail,safeTail,inCodeTail,reservedTail,policyTail,related⟩ := tail
  refine ⟨newCode++code,Word.decodes_append _ _ _ |>.mpr ⟨decoded,decodedTail⟩,
    Word.safe_append _ _ _ |>.mpr ⟨safe,safeTail⟩,
    Word.inCode_append _ _ _ _ |>.mpr ⟨inCode,inCodeTail⟩,?_,?_,?_⟩
  · intro instruction member
    rcases List.mem_append.mp member with first | later
    · exact reserved instruction first
    · exact reservedTail instruction later
  · exact (SDscan.Split.Bridge.policy_append ..).mpr ⟨policy,policyTail⟩
  · simpa only [Word.execute_append] using related

theorem replay_bounded (run : Run 3) (trace : SourceTrace run) (provenance : SourceProvenance run trace) (fuel : Nat) :
    ∀ remaining source target, remaining.length ≤ fuel → History run trace remaining source →
      Boundary run (continuationIndex run remaining source) source target → Replay run remaining source target := by
  induction fuel using Nat.strongRecOn with
  | ind fuel ih =>
    intro remaining source target length history related
    cases remaining with
    | nil => exact ⟨[],trivial,trivial,trivial,(by intro i member; cases member),trivial,related⟩
    | cons instruction rest =>
      change Boundary run (sourceIndex run source) source target at related
      by_cases line : sourceIndex run source = 76
      · rw [line] at related
        obtain ⟨oldCode,newCode,tail,final,split,nonempty,nonstoring,decoded,finalEq,safe,inCode,reserved,postPC,after⟩ :=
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
        simpa only [←split] using replay_append run oldCode newCode tail source target decoded safe inCode reserved nonstoring tailReplay
      · have current := history.position
        have domain := provenance.reads instruction rest source history
        have currentPolicy := ordinary_guard run trace instruction rest (sourceIndex run source)
          current.1 current.2.1 source target history related
        cases rest with
        | nil =>
          have edge := actual_final history
          obtain ⟨decoded,safe,inCode,reserved,after⟩ := boundary_step run trace instruction [] _ 4423 current.1 current.2.1
            line edge source target history related current.2.2 domain
          refine ⟨[instruction],decoded,safe,inCode,(by intro i member; cases List.mem_singleton.mp member; exact reserved),⟨⟨currentPolicy,?_⟩,trivial⟩,after⟩
          intro index member rn returned actual same
          have finished := history.returned
          change (Word.exec instruction source).machine.pc = run.target.entry.machine.x 30 at finished
          have targetFinished := after.pc.symm.trans finished
          have bound : index ≤ 4423 := by simp only [critical,List.mem_cons,List.not_mem_nil,or_false] at member; omega
          exact host_not_index run index bound (targetFinished.symm.trans same)
        | cons following later =>
          have edge := actual_next history (provenance.returns instruction following later source history)
          obtain ⟨decoded,safe,inCode,reserved,after⟩ := boundary_step run trace instruction (following::later) _ _ current.1 current.2.1
            line edge source target history related current.2.2 domain
          have shorter : (following::later).length < fuel := by simp only [List.length_cons] at length ⊢; omega
          have tailReplay := ih (following::later).length shorter (following::later) (Word.exec instruction source)
            (Word.exec instruction target) (Nat.le_refl _) history.next after
          exact replay_append run [instruction] [instruction] (following::later) source target decoded safe inCode
            (by intro i member; cases List.mem_singleton.mp member; exact reserved) ⟨⟨currentPolicy,returns_guard run instruction source target
              (provenance.returns instruction following later source history) after.pc⟩,trivial⟩ tailReplay


theorem completed_path (run : Run 3) : ∃ code,
    Word.Decodes code run.target ∧ Word.Safe code run.target ∧
    Word.InCode (after 3).toArtifact code run.target ∧
    Bridge.PolicyPath (JointGuard run.a) code run.target ∧
    (Word.execute code run.target).machine.pc = run.target.entry.machine.x 30 := by
  obtain ⟨trace⟩ := source_trace run
  have indirect := Bridge.line_indirect
    (Bridge.stage_bridge 3 (Or.inr rfl) protectedSlots Bridge.line_slots) run trace
  have memory := indirect_memory_provenance run trace indirect
  have provenance := memory_source_provenance run trace memory
  obtain ⟨code,decoded,safe,inCode,_reserved,policy,related⟩ :=
    replay_bounded run trace provenance trace.code.length trace.code _ _ (Nat.le_refl _)
      (initial_history run trace) (initial_route run trace)
  have host : (Reference.state 3 run.a run.target).entry.machine.x 30 = run.target.entry.machine.x 30 := by
    rw [run.entry.canonical]
    rfl
  exact ⟨code,decoded,safe,inCode,policy,related.pc.symm.trans (trace.returned.trans host)⟩

#print axioms replay_bounded
#print axioms completed_path
end Layout.Dscan.SlicePR.LineReads
