import Layout.Artifact
import Layout.Composition

/-!
[inferred] Open statements, deliberately outside the Layout library. There are
no admitted proofs here. A proposition definition records a target; it supplies
no inhabitant and therefore cannot be used as a theorem.

@ref LLP 0002.003#31-the-theorem-and-its-trusted-base — separate open obligations from proved exports.
-/
namespace Layout.Scratch
open Validator Showcase.FragmentV1

/-- The requested endpoint, not a theorem. checkArtifact is currently structural:
it neither enforces address opacity nor checks declaration-specific pool alignment.
The pilot does not claim this unrestricted statement is true. -/
def RequestedEndpoint : Prop :=
  ∀ (p : Program) (old new : FragmentV1Machine.Artifact) (cert : Certificate),
    Refines p old → checkArtifact old new cert = true → Refines p new

/-- A future finite address-use certificate/check is needed here. Keeping it an
explicit parameter prevents an opaque assumption from masquerading as a checker. -/
def SufficientEndpoint
    (addressCheck : Program → FragmentV1Machine.Artifact → FragmentV1Machine.Artifact → Certificate → Bool) : Prop :=
  ∀ (p : Program) (old new : FragmentV1Machine.Artifact) (cert : Certificate),
    checkArtifact old new cert = true → addressCheck p old new cert = true →
    Composition.Transfer p old new

/-- The abstract finite-run lifting theorem is proved in Layout.Simulation.
The missing part is to construct a state relation preserving relocated links,
literal pointers, private frame cells, initialized-byte ghosts and access traces,
then establish its one-old-step/zero-or-more-new-steps property. -/
def LocalSimulationEndpoint (rel : Composition.MachineState → Composition.MachineState → Prop) : Prop :=
  Simulation.Forward rel

end Layout.Scratch
