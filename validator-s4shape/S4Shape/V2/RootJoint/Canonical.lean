import S4Shape.V2.RootJoint.DeclarationStage
import S4Shape.V2.RootJoint.NormalDedent
import S4Shape.V2.RootJoint.RefusalStage
import S4Shape.V2.Attempt

-- @ref LLP 0002.003#118-s4-the-route — assemble both root fields from the same closed stages over prepared helper calls.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

structure Subrows : Prop where
  trimCalls : Physical.TrimCalls
  declarationCalls : SnapshotCopy.Declaration.Calls
  declarationEmitCalls : SnapshotCopy.Declaration.EmitCalls
  scanCalls : Indentation.Scan.Calls
  pushEmitCalls : Indentation.PushEmit.Calls
  dedentEmitCalls : Indentation.Dedent.Calls

theorem rows_of_subrows (rows : Subrows) : Rows where
  physical := fun emit scan a previous => Physical.physical_of_tail a (Physical.tail_of_blank rows.trimCalls (Physical.blank_replay a)) previous
  snapshot := fun emit scan a base => SnapshotCopy.snapshot_joint (SnapshotCopy.front_of_declaration (SnapshotCopy.Declaration.replay rows.declarationCalls rows.declarationEmitCalls emit a)) base
  indentationScan := fun emit scan a base =>
    Indentation.replay rows.scanCalls
      (Indentation.changed_of_pop rows.pushEmitCalls rows.scanCalls emit scan
        (Indentation.Pop.replay_of_tail
          (Indentation.Pop.tail_of_normal rows.scanCalls scan
            (Indentation.Normal.replay rows.dedentEmitCalls rows.scanCalls emit scan)))) scan a base
  refusal := fun _ _ a base => Refusal.replay a base

theorem rootProgress_of_subrows (rows : Subrows) : EmitRefines → ScanRefines → RootCompletes :=
  rootProgress (rows_of_subrows rows)

theorem rootMemory_of_subrows (rows : Subrows) : EmitRefines → ScanRefines → RootMemoryAgrees :=
  rootMemory (rows_of_subrows rows)

theorem canonical_of_subrows (rows : Subrows) (emit : EmitRefines) (scan : ScanRefines) :
    RootCompletes ∧ RootMemoryAgrees := ⟨rootProgress_of_subrows rows emit scan,rootMemory_of_subrows rows emit scan⟩

/-- Keep the canonical scan fields supplied by their own lane; both root fields
are projections of the same actual execution witness. -/
theorem semantic_rows_of_joint (rows : Subrows)
    (scanProgress : EmitRefines → IdentRefines → Completes LaserFragment.fn_934 shapeScan ScanPre)
    (scanValues : EmitRefines → IdentRefines → ValuesAgree LaserFragment.fn_934 shapeScan ScanPre)
    (scanMemory : EmitRefines → IdentRefines → MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable) :
    SemanticRows :=
  ⟨scanProgress,scanValues,scanMemory,rootProgress_of_subrows rows,rootMemory_of_subrows rows⟩

theorem canonical_refines_of_joint (rows : Subrows)
    (scanProgress : EmitRefines → IdentRefines → Completes LaserFragment.fn_934 shapeScan ScanPre)
    (scanValues : EmitRefines → IdentRefines → ValuesAgree LaserFragment.fn_934 shapeScan ScanPre)
    (scanMemory : EmitRefines → IdentRefines → MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable) :
    Refines lexerS3 shapeImage.toArtifact :=
  lexer_shape_refines_of_rows (semantic_rows_of_joint rows scanProgress scanValues scanMemory)

#print axioms semantic_rows_of_joint
#print axioms canonical_refines_of_joint
#print axioms rows_of_subrows
#print axioms rootProgress_of_subrows
#print axioms rootMemory_of_subrows
#print axioms canonical_of_subrows
end S4Shape.V2.RootJoint
