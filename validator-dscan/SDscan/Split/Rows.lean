import SDscan.SourceIR

/-! [inferred] Frozen per-physical-site transfers of complete actual executions.
No target execution property is a premise. All completion clauses share one
fuel and final state; safety, observation and ABI cannot use different paths.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the entire canonical completion at each exact substitution.
-/
namespace SDscan.Split
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine

structure Run (cut : Fin 4) where
  a : EntryInput
  memory : Mem
  target : FragmentV1Machine.State
  observation : Observation
  contract : InputContract lexerS3 a memory
  machine : MachineEntry lexerS3 (after cut).machine.mem (after cut).machine.initialized
    (after cut).machine.reg a memory target
  entry : ArtifactEntryFor lexerS3 (after cut).toArtifact a target
  sourceCompletion : MachineCompletion (before cut) a (Reference.state cut a target) observation

/-- [inferred] One exact substitution, including unchanged contextual execution. -/
def TransferRow (cut : Fin 4) : Prop := ∀ run : Run cut,
  MachineCompletion (after cut) run.a run.target run.observation

/-- [observed] Scalar helper at words 1832..1889; only 1832..1875 change. -/
def HelperIdentRow : Prop := TransferRow 0
/-- [observed] Inline identifier at words 3360..3446; changes stop at 3403. -/
def InlineIdentRow : Prop := TransferRow 1
/-- [observed] Ordinary quote content at 3669; gap block 4392..4423. -/
def QuoteRow : Prop := TransferRow 2
/-- [observed] Root LF entry at 76; gap block 4360..4376. -/
def LineRow : Prop := TransferRow 3

end SDscan.Split
