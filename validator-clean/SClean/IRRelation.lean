import SClean.PurePerform
import SClean.HeapEntry

/-!
[inferred] Relate complete IR control states, including suspended caller
frames, while retaining explicit target heap parameters. The entry theorem
uses the actual frozen entryStart configurations of both admitted inputs.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — define the concrete state invariant for pool-relocated replay.
-/
namespace SClean.IRRelation
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Related (a : EntryInput) (sourcePool targetPool : Addr) (source target : Config) : Prop :=
  RelocatedHeap.Related a sourcePool targetPool source.state target.state ∧
    ∃ memory initialized accesses, target = config (fun _ => targetPool) memory initialized accesses source

theorem todo (a : EntryInput) (sourcePool targetPool : Addr) (source target : Config)
    (related : Related a sourcePool targetPool source target) : target.todo = source.todo := by
  obtain ⟨memory,initialized,accesses,equal⟩ := related.2
  subst target
  rfl

theorem with_todo (a : EntryInput) (sourcePool targetPool : Addr) (source target : Config)
    (related : Related a sourcePool targetPool source target) (todo : List Showcase.FragmentV1.Task) :
    Related a sourcePool targetPool {source with todo} {target with todo} := by
  obtain ⟨heaps,memory,initialized,accesses,equal⟩ := related
  subst target
  exact ⟨heaps,memory,initialized,accesses,rfl⟩

theorem entry (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machineEntry : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (artifact : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target)
    (space : ReferenceEntry.Space a base target) :
    Related (ReferenceEntry.input a base) (BitVec.ofNat 64 base+BitVec.ofNat 64 35940) (a.imageBase+BitVec.ofNat 64 24108)
      (Lexer.RootSplit.Init.config (ReferenceEntry.input a base) (ReferenceEntry.state a base target).machine.mem)
      (Lexer.RootSplit.Init.config a memory) := by
  refine ⟨HeapEntry.related a base memory target contract machineEntry artifact space,memory,entryInitialized lexerS3 a,[],?_⟩
  exact (PoolEntry.config a base (ReferenceEntry.state a base target).machine.mem memory target artifact).symm

theorem pure_next (a b : EntryInput) (sourcePool targetPool : Addr) (source target next : Config)
    (related : Related a sourcePool targetPool source target) (eligible : PurePerform.supported source = true)
    (performed : perform lexerS3 source = .ok (.next next)) :
    ∃ final, perform lexerS3 target = .ok (.next final) ∧ Related a sourcePool targetPool next final ∧
      SafeTransition lexerS3 b target.state final.state ∧ ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  obtain ⟨heaps,memory,initialized,accesses,equal⟩ := related
  subst target
  let final := config (fun _ => targetPool) memory initialized accesses next
  have transported := PurePerform.transport (fun _ => targetPool) memory initialized accesses lexerS3 source eligible
  rw [performed] at transported
  have framed := PurePerform.next_memory lexerS3 source next eligible performed
  refine ⟨final,transported,?_,Or.inl rfl,?_⟩
  · exact ⟨PureMemory.heap a sourcePool targetPool source.state (heap source.state memory initialized accesses) next.state
      heaps framed.1 framed.2.1 accesses,memory,initialized,accesses,rfl⟩
  · intro region member readonly address inside
    rfl

theorem pure_statement_next (a b : EntryInput) (sourcePool targetPool : Addr) (source target next : Config)
    (related : Related a sourcePool targetPool source target) (statement : Stmt)
    (eligible : PureStatements.supported statement = true)
    (performed : performStmt lexerS3 source statement = .ok (.next next)) :
    ∃ final, performStmt lexerS3 target statement = .ok (.next final) ∧ Related a sourcePool targetPool next final ∧
      SafeTransition lexerS3 b target.state final.state ∧ ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  obtain ⟨heaps,memory,initialized,accesses,equal⟩ := related
  subst target
  let final := config (fun _ => targetPool) memory initialized accesses next
  have transported := PureStatements.transport (fun _ => targetPool) memory initialized accesses lexerS3 source statement eligible
  rw [performed] at transported
  have framed := PureMemory.statement lexerS3 source next statement eligible performed
  refine ⟨final,transported,?_,Or.inl rfl,?_⟩
  · exact ⟨PureMemory.heap a sourcePool targetPool source.state (heap source.state memory initialized accesses) next.state
      heaps framed.1 framed.2.1 accesses,memory,initialized,accesses,rfl⟩
  · intro region member readonly address inside
    rfl

theorem pure_halt (a b : EntryInput) (sourcePool targetPool : Addr) (source target final : Config) (outcome : Outcome)
    (related : Related a sourcePool targetPool source target) (eligible : PurePerform.supported source = true)
    (performed : perform lexerS3 source = .ok (.halt outcome final)) :
    ∃ targetFinal, perform lexerS3 target = .ok (.halt outcome targetFinal) ∧ Related a sourcePool targetPool final targetFinal ∧
      SafeTransition lexerS3 b target.state targetFinal.state ∧ ImmutablePreserved lexerS3 b target.state.mem targetFinal.state.mem := by
  obtain ⟨heaps,memory,initialized,accesses,equal⟩ := related
  subst target
  let targetFinal := config (fun _ => targetPool) memory initialized accesses final
  have transported := PurePerform.transport (fun _ => targetPool) memory initialized accesses lexerS3 source eligible
  rw [performed] at transported
  have framed := PurePerform.halt_memory lexerS3 source final outcome eligible performed
  refine ⟨targetFinal,transported,?_,Or.inl rfl,?_⟩
  · exact ⟨PureMemory.heap a sourcePool targetPool source.state (heap source.state memory initialized accesses) final.state
      heaps framed.1 framed.2.1 accesses,memory,initialized,accesses,rfl⟩
  · intro region member readonly address inside
    rfl

#print axioms entry
#print axioms pure_next
end SClean.IRRelation
