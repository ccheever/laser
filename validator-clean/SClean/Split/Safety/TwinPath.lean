import SClean.Split.Safety.TwinAccess

/-!
[inferred] The independent admitted source path supplies every shadow safety
premise. Deterministic relative control aligns that complete path with Run.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close global ordinary-access provenance on actual source traces.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source SPromote.promotedImage SClean.cleanImage

def CallerPath (run : Run) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,source =>
    (sourceIndex source ≠ 4996 → ∀ event ∈ Lower.accesses instruction source.machine, FixedRange run.a event) ∧
      CallerPath run rest (Word.exec instruction source)

theorem caller_append (run : Run) (left right : List Arm64.Instr) (source : FragmentV1Machine.State) :
    CallerPath run (left++right) source ↔ CallerPath run left source ∧ CallerPath run right (Word.execute left source) := by
  induction left generalizing source with
  | nil => simp [CallerPath,Word.execute]
  | cons instruction rest ih => simp [CallerPath,Word.execute,ih,and_assoc]

theorem shadow_host_excluded (run : Run) (index : Nat) (bound : index < 8985) :
    run.target.machine.x 30 ≠ BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*index) := by
  have gap := run.space.separate (Fresh.hostRegion (run.target.machine.x 30)) (by simp [Fresh.forbidden])
  change run.base+2^33 ≤ (run.target.machine.x 30).toNat ∨ (run.target.machine.x 30).toNat+1 ≤ run.base at gap
  intro same
  have numeric := congrArg BitVec.toNat same
  have baseBound := run.space.bound
  rw [Lower.add_toNat _ (4*index) (by rw [shadow_base_value]; dsimp [shadowBase]; omega),shadow_base_value] at numeric
  dsimp [shadowBase] at numeric
  omega

theorem twin_current (run : Run) (source other : FragmentV1Machine.State) (index : Nat)
    (related : TwinRelated run index source other) (bound : index < 8985)
    (otherPC : other.machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*index))
    (otherInstructions : List Arm64.Instr)
    (located : Word.Located SPromote.promotedImage otherInstructions other)
    (returned : (Word.execute otherInstructions other).machine.pc = other.entry.machine.x 30) :
    ∃ rest, otherInstructions = Position.source index::rest := by
  have base : other.entry.input.imageBase = BitVec.ofNat 64 (shadowBase run) := by rw [related.otherEntry]; rfl
  have coordinate := sourceIndex_of_pc other index bound (by rw [base]; exact otherPC)
  cases otherInstructions with
  | nil =>
    have host : other.machine.pc = run.target.machine.x 30 := by
      change other.machine.pc = other.entry.machine.x 30 at returned
      rw [related.otherEntry] at returned
      exact returned
    exact False.elim (shadow_host_excluded run index bound (host.symm.trans otherPC))
  | cons instruction rest =>
    obtain ⟨found,foundBound,actual,pc⟩ := source_instruction other instruction located.1
    have foundCoordinate := sourceIndex_of_pc other found foundBound pc
    have same : found = index := foundCoordinate.symm.trans coordinate
    rw [same] at actual
    exact ⟨rest,congrArg (fun head => head::rest) actual.symm⟩

theorem twin_caller_path (run : Run) (instructions : List Arm64.Instr) (source other : FragmentV1Machine.State)
    (entry : source.entry.input.imageBase = BitVec.ofNat 64 run.base)
    (related : TwinRelated run (sourceIndex source) source other)
    (otherPC : other.machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*sourceIndex source))
    (origins : SourceOrigins run.a.frames (BitVec.ofNat 64 run.base) (run.target.machine.x 30) source)
    (history : GuardHistory (sourceIndex source) source.machine)
    (located : Word.Located SPromote.promotedImage instructions source) (safe : Word.Safe instructions source)
    (scope : SPromote.AccessClass.Path run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken instructions source)
    (otherInstructions : List Arm64.Instr)
    (otherLocated : Word.Located SPromote.promotedImage otherInstructions other) (otherSafe : Word.Safe otherInstructions other)
    (otherScope : SPromote.AccessClass.Path run.a.frames (BitVec.ofNat 64 (shadowBase run)) SPromote.Context.proposal.taken otherInstructions other)
    (otherReturned : (Word.execute otherInstructions other).machine.pc = other.entry.machine.x 30) : CallerPath run instructions source := by
  induction instructions generalizing source other otherInstructions with
  | nil => trivial
  | cons instruction rest ih =>
    obtain ⟨index,bound,actual,pc⟩ := source_instruction source instruction located.1
    have coordinate := sourceIndex_of_pc source index bound pc
    rw [coordinate] at related otherPC history
    obtain ⟨otherRest,otherActual⟩ := twin_current run source other index related bound otherPC otherInstructions otherLocated otherReturned
    rw [actual] at otherActual
    subst otherInstructions
    have sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index) := by simpa only [entry] using pc
    refine ⟨?_,?_⟩
    · intro notPool
      rw [coordinate] at notPool
      have range := twin_access_range run index source other related bound notPool (actual.symm ▸ safe.1) (actual.symm ▸ otherSafe.1)
      rw [actual] at range
      exact range
    · cases rest with
      | nil => trivial
      | cons next tail =>
        obtain ⟨nextIndex,nextBound,_,nextPC⟩ := source_instruction (Word.exec instruction source) next located.2.1
        have nextCoordinate := sourceIndex_of_pc (Word.exec instruction source) nextIndex nextBound nextPC
        have nextLocation : (Word.exec (Position.source index) source).machine.pc =
            BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := by
          simpa only [actual,Word.exec_entry,entry] using nextPC
        have advanced := twin_source_step run index nextIndex source other related bound nextBound sourcePC otherPC nextLocation
          origins.link history (actual.symm ▸ safe.1) (actual.symm ▸ otherSafe.1) (actual.symm ▸ scope.1) (actual.symm ▸ otherScope.1)
        have nextOrigins := source_origins_step run.a.frames (BitVec.ofNat 64 run.base) (run.target.machine.x 30)
          source index bound sourcePC run.entry.frameNoWrap origins (actual.symm ▸ safe.1) (actual.symm ▸ scope.1)
        have nextHistory := guard_history_step run source index nextIndex bound sourcePC nextLocation origins.link history
        rw [actual] at advanced nextOrigins nextHistory
        have ready : TwinRelated run (sourceIndex (Word.exec instruction source)) (Word.exec instruction source) (Word.exec instruction other) := by
          rw [nextCoordinate]; exact advanced.1
        have readyPC : (Word.exec instruction other).machine.pc =
            BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*sourceIndex (Word.exec instruction source)) := by
          rw [nextCoordinate]; exact advanced.2
        have readyHistory : GuardHistory (sourceIndex (Word.exec instruction source)) (Word.exec instruction source).machine := by
          rw [nextCoordinate]; exact nextHistory
        exact ih (Word.exec instruction source) (Word.exec instruction other) entry ready readyPC nextOrigins readyHistory
          located.2 safe.2 scope.2 otherRest otherLocated.2 otherSafe.2 otherScope.2 otherReturned

end SClean.Split.Safety
