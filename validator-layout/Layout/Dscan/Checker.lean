import Layout.Artifact
import SDscan.Image

/-! [inferred] The dscan layout boundary includes its undecodable holes.
No semantic policy or proof is accepted as part of the finite certificate.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — layout the actual sparse dscan image, including its unchanged suffix.
-/
namespace Layout.Dscan
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false

abbrev oldImage := SDscan.dscanImage
def oldWords : Array (BitVec 32) := oldImage.words.toArray

structure Candidate where
  words : Array (BitVec 32)
  map : Layout.Certificate

def Candidate.artifact (c : Candidate) : Artifact :=
  Layout.artifact oldImage.toArtifact c.words c.map

/-- Allocation and frame metadata remain those of the proved image. Only
the artifact projection is consumed by the headline. -/
def Candidate.image (c : Candidate) : Image :=
  { oldImage with
    words := c.words.toList
    entryOffset := c.artifact.entryOffset
    codeBitmap := c.artifact.codeBitmap
    poolOffsets := c.artifact.poolOffsets
    codeWords := c.map.newCodeWords
    intentions := []
    nodes := []
    calls := [] }

theorem Candidate.toArtifact (c : Candidate) : c.image.toArtifact = c.artifact := rfl

/-- An opaque block consists ONLY of undecodable words. An actual old step
cannot execute any of them. This also keeps dead padding byte for byte. -/
def opaqueBlock (old new : Array (BitVec 32)) (b : Block) : Bool :=
  decide (b.edit = .unchanged) && (List.range b.words).all fun k =>
    match old[b.oldStart+k]?, new[b.newStart+k]? with
    | some a, some z => a == z && decide (decode a = none)
    | _, _ => false

def structural (old new : Array (BitVec 32)) (c : Layout.Certificate) : Bool :=
  0 < c.oldCodeWords && 0 < c.newCodeWords &&
  c.oldCodeWords ≤ old.size && c.newCodeWords ≤ new.size &&
  4*old.size < 2^32 && 4*new.size < 2^32 &&
  partitions c && c.isLeader (4*c.oldEntry) &&
  c.relocate (4*c.oldEntry) == some (4*c.newEntry) &&
  old.toList.drop c.oldCodeWords == new.toList.drop c.newCodeWords &&
  c.blocks.all (fun b => Layout.block c old new b || opaqueBlock old new b)

/-- This is the exact acceptance predicate in the frozen headline. The
declaration alignment check cannot be inferred from word alignment alone. -/
def check (c : Candidate) : Bool :=
  c.map.oldCodeWords == 4423 && c.map.oldEntry == 0 &&
  structural oldWords c.words c.map &&
  (c.artifact.poolOffsets.zip lexerS3.constants).all (fun pair =>
    0 < pair.2.alignment && pair.1.offset % pair.2.alignment == 0)

def Headline : Prop := ∀ c : Candidate, check c = true → Refines lexerS3 c.image.toArtifact

/-- The sibling's future literal words and block map must discharge this
separate statement in the kernel; evaluation acceptance is insufficient. -/
def InstanceStatement (words : Array (BitVec 32)) (map : Layout.Certificate) : Prop :=
  check ⟨words,map⟩ = true

end Layout.Dscan
