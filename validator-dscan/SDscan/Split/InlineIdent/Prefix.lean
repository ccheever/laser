import SDscan.SourceWitness

/-! [inferred] Prefix facts recovered from the frozen Run interface.
These preserve actual initialized padding without assuming descriptor origins.
-- @ref LLP 0002.003#118-s4-the-route — carry the entry padding through actual prefixes.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem read_after (initial : FragmentV1Machine.State) (code : List Arm64.Instr)
    (address : Addr) (width : Nat)
    (allowed : AccessAllowed initial ⟨true,address,width⟩) :
    AccessAllowed (Word.execute code initial) ⟨true,address,width⟩ := by
  rcases allowed with ⟨nowrap,region,member,regionNoWrap,lower,upper,initialized⟩
  refine ⟨nowrap,region,?_,regionNoWrap,lower,upper,?_⟩
  · simpa only [Word.execute_entry] using member
  · intro i bound
    exact Word.execute_initialized code initial _ (initialized i bound)

theorem target_prefix_read (run : Run 1) (code : List Arm64.Instr)
    (offset width : Nat) (positive : 0 < width) (bound : offset+width ≤ run.a.n+64) :
    AccessAllowed (Word.execute code run.target) ⟨true,run.a.source+BitVec.ofNat 64 offset,width⟩ :=
  read_after run.target code _ width
    (Contract.source_read (after 1) run.a run.memory run.target run.contract run.machine run.entry
      offset width positive bound)

theorem source_prefix_read (run : Run 1) (code : List Arm64.Instr)
    (offset width : Nat) (positive : 0 < width) (bound : offset+width ≤ run.a.n+64) :
    AccessAllowed (Word.execute code (Reference.state 1 run.a run.target))
      ⟨true,run.a.source+BitVec.ofNat 64 offset,width⟩ := by
  have contract := Reference.admitted 1 run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine 1 run.a run.memory run.target run.machine
  have entry := Reference.artifact 1 run.a run.target run.entry
  exact read_after _ code _ width (Contract.source_read (before 1) run.a _ _ contract machine entry
    offset width positive bound)

theorem source_prefix_byte (run : Run 1) (code : List Arm64.Instr)
    (safe : Word.Safe code (Reference.state 1 run.a run.target))
    (offset : Nat) (bound : offset < run.a.n+64) :
    (Word.execute code (Reference.state 1 run.a run.target)).machine.mem
      (run.a.source+BitVec.ofNat 64 offset) =
      (Reference.state 1 run.a run.target).machine.mem (run.a.source+BitVec.ofNat 64 offset) := by
  have contract := Reference.admitted 1 run.a run.memory run.target run.contract run.machine run.entry
  have entry := Reference.artifact 1 run.a run.target run.entry
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 (before 1) run.a _ contract entry
  have sourceMember := Contract.source_member run.a
  have regions : (Reference.state 1 run.a run.target).entry.regions = entryRegions lexerS3 run.a := rfl
  apply Word.execute_immutable code _ runtime.compatible safe (Contract.sourceRegion run.a)
  · rw [regions]; exact sourceMember
  · rfl
  · exact Hoare.CoreRules.region_offset_contains _ (Contract.source_noWrap run.a _ contract) offset bound

theorem source_prefix_padding (run : Run 1) (code : List Arm64.Instr)
    (safe : Word.Safe code (Reference.state 1 run.a run.target)) (i : Nat) (bound : i < 64) :
    (Word.execute code (Reference.state 1 run.a run.target)).machine.mem
      (run.a.source+BitVec.ofNat 64 (run.a.n+i)) = 10 := by
  rw [source_prefix_byte run code safe (run.a.n+i) (by omega)]
  have contract := Reference.admitted 1 run.a run.memory run.target run.contract run.machine run.entry
  exact Contract.machine_padding (before 1) run.a _ _ contract
    (Reference.machine 1 run.a run.memory run.target run.machine) i bound

#print axioms source_prefix_padding
end SDscan.Split.InlineIdent
