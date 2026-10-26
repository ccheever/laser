import S4Shape.V2.RootJoint.CallsClosed
import S4Shape.V2.RootJoint.DeclarationStage
import S4Shape.V2.RootJoint.NormalDedent
import S4Shape.V2.RootJoint.RefusalStage
import S4Shape.V2.Attempt

-- @ref LLP 0002.003#118-s4-the-route — assemble both root fields from the same stages over the six closed direct call families.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

theorem rows_of_direct_calls (rows : CallsDirect.Rows) : Rows where
  physical := fun _ _ a previous => Physical.physical_of_tail a (Physical.tail_of_blank rows.trim (Physical.blank_replay a)) previous
  snapshot := fun emit _ a base => SnapshotCopy.snapshot_joint (SnapshotCopy.front_of_declaration (SnapshotCopy.Declaration.replay rows.declaration rows.declarationEmit emit a)) base
  indentationScan := fun emit scan a base =>
    Indentation.replay rows.scan
      (Indentation.changed_of_pop rows.pushEmit rows.scan emit scan
        (Indentation.Pop.replay_of_tail
          (Indentation.Pop.tail_of_normal rows.scan scan
            (Indentation.Normal.replay rows.dedentEmit rows.scan emit scan)))) scan a base
  refusal := fun _ _ a base => Refusal.replay a base

theorem rootProgress_of_direct_calls (rows : CallsDirect.Rows) : EmitRefines → ScanRefines → RootCompletes :=
  rootProgress (rows_of_direct_calls rows)

theorem rootMemory_of_direct_calls (rows : CallsDirect.Rows) : EmitRefines → ScanRefines → RootMemoryAgrees :=
  rootMemory (rows_of_direct_calls rows)

theorem canonical_of_direct_calls (rows : CallsDirect.Rows) (emit : EmitRefines) (scan : ScanRefines) :
    RootCompletes ∧ RootMemoryAgrees := ⟨rootProgress_of_direct_calls rows emit scan,rootMemory_of_direct_calls rows emit scan⟩

/-- Keep the canonical scan fields supplied by their own lane; both root fields
are projections of the same actual execution witness. -/
theorem semantic_rows_of_joint (rows : CallsDirect.Rows)
    (scanProgress : EmitRefines → IdentRefines → Completes LaserFragment.fn_934 shapeScan ScanPre)
    (scanValues : EmitRefines → IdentRefines → ValuesAgree LaserFragment.fn_934 shapeScan ScanPre)
    (scanMemory : EmitRefines → IdentRefines → MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable) :
    SemanticRows :=
  ⟨scanProgress,scanValues,scanMemory,rootProgress_of_direct_calls rows,rootMemory_of_direct_calls rows⟩

theorem canonical_refines_of_joint (rows : CallsDirect.Rows)
    (scanProgress : EmitRefines → IdentRefines → Completes LaserFragment.fn_934 shapeScan ScanPre)
    (scanValues : EmitRefines → IdentRefines → ValuesAgree LaserFragment.fn_934 shapeScan ScanPre)
    (scanMemory : EmitRefines → IdentRefines → MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable) :
    Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows (semantic_rows_of_joint rows scanProgress scanValues scanMemory)

/-- Both root fields are now closed over actual helper executions. -/
theorem root_progress : EmitRefines → ScanRefines → RootCompletes :=
  rootProgress_of_direct_calls direct_rows

theorem root_memory : EmitRefines → ScanRefines → RootMemoryAgrees :=
  rootMemory_of_direct_calls direct_rows

#print axioms root_progress
#print axioms root_memory

#print axioms semantic_rows_of_joint
#print axioms canonical_refines_of_joint
#print axioms rows_of_direct_calls
#print axioms rootProgress_of_direct_calls
#print axioms rootMemory_of_direct_calls
#print axioms canonical_of_direct_calls
end S4Shape.V2.RootJoint
