import S4Shape.V2.Program
import S4Shape.V2.IdentCode
import S4Shape.V2.EntryShape
import Lean

/-!
[observed] The compilation view uses the canonical literal callers. The former
CallerNormalForms interface is now discharged by reflexivity; compilation and
certificate checks remain kernel proofs over those literals.
-- @ref LLP 0002.003#34-producers — candidate normal forms require separate kernel evidence.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def compilationEmit : Function := { LaserFragment.fn_933 with
  locals := EmitProof.flatLocals, body := EmitProof.flatCode }
def compilationIdent : Function := { LaserFragment.fn_945 with
  locals := IdentProof.identLocals, body := IdentProof.identCode }

theorem compilation_emit_eq : shapeEmit = compilationEmit := rfl

theorem compilation_ident_eq : shapeIdent = compilationIdent := rfl

def compilationScan : Function := shapeScan
def compilationRoot : Function := shapeRoot

def compilationProgram : Program := { shapeProgram with functions := [
    LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944,
    LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948,
    compilationEmit, LaserFragment.fn_943, compilationIdent, LaserFragment.fn_949,
    LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946,
    LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951,
    compilationScan, compilationRoot] }

def compilationAllocation : AllocationCandidate := plan compilationProgram

/-- Retained as a reflexive certificate for the former construction interface. -/
structure CallerNormalForms : Prop where
  scan : shapeScan = compilationScan
  root : shapeRoot = compilationRoot

theorem caller_normal_forms : CallerNormalForms := ⟨rfl,rfl⟩

theorem compilation_program_eq : shapeProgram = compilationProgram := rfl

theorem compilation_allocation_eq : shapeAllocation = compilationAllocation :=
  congrArg plan compilation_program_eq

end S4Shape.V2
