import Layout.Checker
import Validator.Showcase.FragmentV1Machine

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — [inferred] include artifact metadata in the proposed composition boundary.
namespace Layout
open Validator Showcase.FragmentV1.FragmentV1Machine

/-- Construct metadata instead of trusting a second independently supplied copy.
Pool offsets remain relative to the unchanged suffix. Source-declaration alignment
and the other Compatible clauses are still obligations of semantic soundness. -/
def artifact (old : Artifact) (words : Array (BitVec 32)) (c : Certificate) : Artifact := {
  words := words.toList
  entryOffset := 4*c.newEntry
  codeBitmap := List.replicate c.newCodeWords true ++
    List.replicate (words.size-c.newCodeWords) false
  poolOffsets := old.poolOffsets.map fun p =>
    {p with offset := 4*c.newCodeWords+(p.offset-4*c.oldCodeWords)} }

def checkArtifact (old new : Artifact) (c : Certificate) : Bool :=
  check old.words.toArray new.words.toArray c &&
  old.entryOffset == 4*c.oldEntry &&
  old.codeBitmap == (List.replicate c.oldCodeWords true ++
    List.replicate (old.words.length-c.oldCodeWords) false) &&
  new.entryOffset == 4*c.newEntry &&
  new.codeBitmap == (artifact old new.words.toArray c).codeBitmap &&
  decide (new.poolOffsets = (artifact old new.words.toArray c).poolOffsets)

end Layout
