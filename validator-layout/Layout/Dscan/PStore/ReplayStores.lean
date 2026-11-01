import Layout.Dscan.PStore.LineStores
import SDscan.Split.Bridge.Headline

/-! [observed] Add a store monitor to the final Line replay. Existing stage
replay supplies stages 1–3; unchanged instructions transport their actual
addresses, and the native Line list is non-storing at every interior.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain actual prefix stores through image 4.
-/
namespace Layout.Dscan.PStore.LinePolicy
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def StoreGuard (a : EntryInput) (instruction : Instr) (state : FragmentV1Machine.State) : Prop :=
  Bridge.DirectFrameStore instruction = false →
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside a.frames SPromote.Context.links address bytes

theorem source_guard (run : Run 3) (trace : SourceTrace run) (instruction : Instr)
    (rest : List Instr) (state : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) state) : StoreGuard run.a instruction state := by
  have footprint := Bridge.line_source_footprint
    (Bridge.stage_bridge 3 (Or.inr rfl) protectedSlots Bridge.line_slots)
    run trace instruction rest state history
  intro direct address bytes stored
  exact outside_subset run.a.frames address bytes protectedSlots SPromote.Context.links
    (fun _ member => List.mem_append_right rootSlots member)
    (footprint.stores direct address bytes stored)

theorem ordinary_guard (run : Run 3) (trace : SourceTrace run) (instruction : Instr)
    (rest : List Instr) (index : Nat) (bound : index < 4423)
    (actual : codeAt index = some instruction) (source target : FragmentV1Machine.State)
    (history : History run trace (instruction::rest) source)
    (related : Boundary run index source target) : StoreGuard run.a instruction target := by
  have inputs := demand_inputs index bound instruction actual
  have shape := context_data_shape instruction (context_form instruction (source_context index bound instruction actual).2)
  intro direct address bytes stored
  cases shape with
  | free _ checked =>
    rw [(data_free_effects instruction checked target.machine).2] at stored
    contradiction
  | memory load size rt rn mode plain =>
    have addresses := memory_addresses (live index) source.machine target.machine related.data related.heap.stack
      load size rt rn mode inputs
    apply source_guard run trace _ rest source history direct address bytes
    cases load <;> simpa only [Arm64.Conformance.stores,addresses] using stored

theorem nonstoring_path (a : EntryInput) (code : List Instr) (state : FragmentV1Machine.State)
    (checked : code.all SShape.Split.Control.nonStoring = true) :
    Bridge.PolicyPath (StoreGuard a) code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    refine ⟨?_,?_⟩
    · intro _ address bytes member
      rw [SShape.Split.Control.nonStoring_stores instruction parts.1 state.machine] at member
      contradiction
    · exact ih (Word.exec instruction state) parts.2

def Replay (run : Run 3) (remaining : List Instr) (source target : FragmentV1Machine.State) : Prop :=
  ∃ code, Word.Decodes code target ∧ Word.Safe code target ∧ Word.InCode (after 3).toArtifact code target ∧
    (∀ instruction ∈ code, ReservedInstruction instruction) ∧
    SDscan.Split.Bridge.PolicyPath (StoreGuard run.a) code target ∧
    Boundary run 4423 (Word.execute remaining source) (Word.execute code target)

def continuationIndex (run : Run 3) (remaining : List Instr) (source : FragmentV1Machine.State) : Nat :=
  match remaining with | [] => 4423 | _::_ => sourceIndex run source

theorem replay_append (run : Run 3) (oldCode newCode rest : List Instr) (source target : FragmentV1Machine.State)
    (decoded : Word.Decodes newCode target) (safe : Word.Safe newCode target)
    (inCode : Word.InCode (after 3).toArtifact newCode target)
    (reserved : ∀ instruction ∈ newCode, ReservedInstruction instruction)
    (policy : SDscan.Split.Bridge.PolicyPath (StoreGuard run.a) newCode target)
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
        simpa only [←split] using replay_append run oldCode newCode tail source target decoded safe inCode reserved (nonstoring_path run.a _ _ nonstoring) tailReplay
      · have current := history.position
        have domain := provenance.reads instruction rest source history
        have currentPolicy := ordinary_guard run trace instruction rest (sourceIndex run source)
          current.1 current.2.1 source target history related
        cases rest with
        | nil =>
          have edge := actual_final history
          obtain ⟨decoded,safe,inCode,reserved,after⟩ := boundary_step run trace instruction [] _ 4423 current.1 current.2.1
            line edge source target history related current.2.2 domain
          exact ⟨[instruction],decoded,safe,inCode,(by intro i member; cases List.mem_singleton.mp member; exact reserved),⟨currentPolicy,trivial⟩,after⟩
        | cons following later =>
          have edge := actual_next history (provenance.returns instruction following later source history)
          obtain ⟨decoded,safe,inCode,reserved,after⟩ := boundary_step run trace instruction (following::later) _ _ current.1 current.2.1
            line edge source target history related current.2.2 domain
          have shorter : (following::later).length < fuel := by simp only [List.length_cons] at length ⊢; omega
          have tailReplay := ih (following::later).length shorter (following::later) (Word.exec instruction source)
            (Word.exec instruction target) (Nat.le_refl _) history.next after
          exact replay_append run [instruction] [instruction] (following::later) source target decoded safe inCode
            (by intro i member; cases List.mem_singleton.mp member; exact reserved) ⟨currentPolicy,trivial⟩ tailReplay


theorem completed_path (run : Run 3) : ∃ code,
    Word.Decodes code run.target ∧ Word.Safe code run.target ∧
    Word.InCode (after 3).toArtifact code run.target ∧
    Bridge.PolicyPath (StoreGuard run.a) code run.target ∧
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
end Layout.Dscan.PStore.LinePolicy
