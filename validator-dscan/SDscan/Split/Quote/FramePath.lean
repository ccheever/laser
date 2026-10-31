import SDscan.Split.Quote.MemoryPair
import SDscan.Split.Quote.TargetPath
import SDscan.Split.Quote.AtCode
import SDscan.Split.Quote.UnchangedFetch

/-! [inferred] Refusal and recovery access only fixed frame offsets. Their
safety and initialization ghosts transfer without comparing dead cursors,
byte temporaries or flags at the exhausted join.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — transfer the complete real frame-only continuation.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def frameOnly : Arm64.Instr → Bool
  | .memory _ _ _ n (.offset _) => n == 6
  | .memory .. | .pair .. | .literal .. => false
  | _ => true

theorem frameOnly_events (instruction : Arm64.Instr) (yes : frameOnly instruction = true)
    (s t : Arm64.State) (frame : s.x 6 = t.x 6) :
    Lower.accesses instruction s = Lower.accesses instruction t ∧
    Arm64.Conformance.stores instruction s = Arm64.Conformance.stores instruction t := by
  cases instruction <;> try exact ⟨rfl,rfl⟩
  case memory load size d n mode =>
    cases mode <;> simp only [frameOnly] at yes <;> try contradiction
    have base : n = (6 : Arm64.Reg) := by simpa only [beq_iff_eq] using yes
    subst n
    cases load <;> simp [Lower.accesses,Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,frame]
  case pair => contradiction
  case literal => contradiction

theorem safe_frame_path (code : List Arm64.Instr)
    (checked : code.all frameOnly = true) (reserved : ∀ instruction ∈ code, ReservedInstruction instruction)
    (s t : FragmentV1Machine.State) (frame : s.machine.x 6 = t.machine.x 6)
    (regions : s.entry.regions = t.entry.regions) (ghosts : s.initialized = t.initialized)
    (safe : Word.Safe code s) : Word.Safe code t ∧ (Word.execute code s).initialized = (Word.execute code t).initialized := by
  induction code generalizing s t with
  | nil => exact ⟨trivial,ghosts⟩
  | cons instruction rest ih =>
    have checks := Bool.and_eq_true_iff.mp checked
    have events := frameOnly_events instruction checks.1 s.machine t.machine frame
    have one := safe_transfer instruction s t regions ghosts events.1 ⟨safe.1,trivial⟩
    have kept := reserved instruction (List.mem_cons_self ..)
    have nextFrame : (Word.exec instruction s).machine.x 6 = (Word.exec instruction t).machine.x 6 :=
      (kept s.machine).2.1.trans (frame.trans (kept t.machine).2.1.symm)
    have tail := ih checks.2 (fun word member => reserved word (List.mem_cons_of_mem instruction member))
      (Word.exec instruction s) (Word.exec instruction t) nextFrame regions
      (exec_ghosts instruction s t ghosts events.2) safe.2
    exact ⟨⟨one.1,tail.1⟩,tail.2⟩

theorem sourceAt_target_path (indices : List Nat) (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (atPC : SourceAt indices state) (safe : Word.Safe (sourceWords indices) state)
    (bounds : ∀ i ∈ indices, i < 4359 ∧ i ≠ 3669) : TargetPath (sourceWords indices) state := by
  induction indices generalizing state with
  | nil => exact TargetPath.nil state
  | cons i rest ih =>
    have bound := bounds i (List.mem_cons_self ..)
    have fetched := unchanged_fetched i bound.1 bound.2 state runtime atPC.1
    have tail := ih (Word.exec (Dead.code i) state) (runtime.after _ safe.1) atPC.2 safe.2
      (fun j member => bounds j (List.mem_cons_of_mem i member))
    exact ⟨⟨fetched.1.1,tail.decoded⟩,safe,⟨fetched.2.1,tail.inCode⟩,by
      intro instruction member
      rcases List.mem_cons.mp member with same | later
      · subst instruction
        exact (source_decode_reserved i bound.1).2
      · exact tail.reserved instruction later⟩

theorem atCode_target_path (indices : List Nat) (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (words : sourceWords indices = code) (atPC : AtCode indices code state) (safe : Word.Safe code state)
    (bounds : ∀ i ∈ indices, i < 4359 ∧ i ≠ 3669) : TargetPath code state := by
  rw [←words] at atPC safe ⊢
  exact sourceAt_target_path indices state runtime ((atCode_source indices state).mp atPC) safe bounds

#print axioms safe_frame_path
#print axioms atCode_target_path
end SDscan.Split.Quote
