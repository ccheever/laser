import S4Shape.V2.RootJoint.Canonical
import S4Shape.V2.Root.ProgressLiteralPhysical
import S4Shape.V2.Root.ProgressLiteralEof

-- @ref LLP 0002.003#118-s4-the-route — lift already closed literal progress pieces into the same protected byte replay used by both root fields.
namespace S4Shape.V2.RootJoint.ProgressPieces
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- The old progress prefix already contains safety and immutable protection;
only its actual byte effect is added to obtain the joint prefix. -/
theorem of_progress (o : Origin) (frozen : RootSplit.Path o.af c t)
    (variant : RootProgress.ReplayPrefix o.av d u) (bytes : ByteEffect (rootWrites o.af) d.state u.state) :
    Nonempty (Prefix o c d t u) := ⟨⟨frozen.count,frozen.steps,variant,bytes⟩⟩

/-- Reuse progress's closed real outer-loop admission, together with S3's
checked source header. The literal changes only its pending tasks. -/
theorem outer_header (o : Origin) (h : RootSplit.Head) (d : Config)
    (inv : HeaderInv o.af h) (paired : RootProgress.Literal.HeaderPair o.af h d) :
    ∃ t, Nonempty (Prefix o h.c d t {d with todo :=
      if h.s.base < o.af.n then (Task.stmt RootProgress.Literal.body :: RootProgress.Literal.marker h.s.base o.af.n)
      else RootProgress.Literal.outerRest}) := by
  obtain ⟨t,path,root,constants,todo⟩ := RootPhysical.header_admission o.af h inv
  obtain ⟨variant⟩ := RootProgress.Literal.literal_header_admission o.af o.av h d inv paired
  exact ⟨t,of_progress o (RootPhysical.path_of_read inv.2.2.1 path) variant (.refl _ _)⟩

/-- The suppressed EOF prefix is the closed progress proof, with reflexive
bytes because all six literal steps are administrative. -/
theorem eof_suppressed (o : Origin) (frozen : RootSplit.Path o.af c t)
    (todo : d.todo=RootProgress.Literal.outerRest)
    (test : evalBool d.frame d.state RootProgress.Literal.returnCondition = .ok false) :
    Nonempty (Prefix o c d t {d with todo := [.stmt RootProgress.Literal.returnSetup]}) := by
  obtain ⟨variant⟩ := RootProgress.Literal.literal_eof_suppressed_prefix o.av d todo test
  exact of_progress o frozen variant (.refl _ _)

/-- Progress's closed scalar return and the closed memory effect have the same
literal subtree. Their endpoint is one `Replayed`, including public bytes. -/
theorem terminal (af av : EntryInput) (c d : Config) (paired : RootProgress.Literal.ReturnPair af c d)
    (bytesBefore : PublicEqual (Public af) c d) (fuel : Nat) (frozen : Result)
    (executed : run lexerS3 fuel c=frozen) (returned : ∃ values, frozen.outcome = .returned values) :
    Nonempty (Replayed af av frozen d) := by
  let values := [u64 (Observation.visibleCount paired.state),u64 paired.state.nref,u64 paired.consumed]
  obtain ⟨source⟩ := RootProgress.Lockstep.scalar_return lexerS3 af c RootSplit.returnSetup
    LaserFragment.fn_935.locals Observation.keep (Observation.env paired.state paired.consumed)
    (Observation.finalEnv paired.state paired.consumed) values paired.frozenTodo paired.frozenCallers
    paired.frozenLive.shape paired.frozenLive.distinct (agrees_of_inputs paired.frozenReads)
    (Observation.setup_exec paired.state paired.consumed paired.refusalBound)
    (by rw [paired.frozenLive.results]; rfl) (by rw [paired.frozenLive.results]; rfl)
  obtain ⟨variantFuel,result,runV,returnedV,safe,immutable,effect⟩ := Return.literal_suffix av d paired.state paired.consumed
    paired.variantLive (agrees_of_inputs paired.variantReads) paired.variantTodo paired.variantCallers paired.refusalBound
  have same : source.result=frozen := RootMemory.completed_results_equal lexerS3 c source.fuel fuel source.result frozen
    source.executed executed (by rw [source.returned]; intro impossible; cases impossible)
    (by obtain ⟨vs,h⟩ := returned; rw [h]; intro impossible; cases impossible)
  have memory : PublicEqual (Public af) frozen.config result.config := by
    intro addr member
    obtain ⟨bytes,bits⟩ := bytesBefore addr member
    have unchanged := effect.2.2.2.2.1 addr (by intro impossible; cases impossible)
    rw [←same,source.memory,source.initialized]
    exact ⟨bytes.trans unchanged.1.symm,bits.trans unchanged.2.symm⟩
  exact ⟨{
    fuel := variantFuel
    result := result
    values := values
    run := runV
    returned := returnedV
    outcome := returnedV.trans (by rw [←same,source.returned])
    initialized := RootProgress.public_initialized_of_equal memory
    safe := safe
    immutable := immutable
    memory := memory
    bytes := CallLockstep.effect_bytes (effect.weaken (fun _ h => h.elim)) }⟩

#print axioms outer_header
#print axioms eof_suppressed
#print axioms terminal
end S4Shape.V2.RootJoint.ProgressPieces
