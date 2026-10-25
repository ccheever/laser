import Validator.Lower.FragmentV1.Erasure

/-!
[observed] The frozen StateRel checks only a task head. These lemmas expose
what a structured continuation relation must strengthen before a generic
simulation instance can be constructed. No interface is changed here.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — statement composition needs the complete continuation.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1

@[simp] theorem controlPoint_matches_cons (point : ControlPoint) (task : Task)
    (xs ys : List Task) : point.matches (task :: xs) = point.matches (task :: ys) := by
  cases point <;> cases task <;> rfl

/-- Changing the entire tail of the active continuation preserves frozen StateRel. -/
theorem stateRel_tail (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (task : Task) (xs ys : List Task)
    (h : StateRel p image a {ir with todo := task :: xs} s) :
    StateRel p image a {ir with todo := task :: ys} s := by
  apply stateRel_relabel p image a {ir with todo := task :: xs} s (task :: ys) h
  obtain ⟨node, hn, hf, ht, hp⟩ := h.control
  exact ⟨node, hn, hf, (controlPoint_matches_cons node.source task xs ys) ▸ ht, hp⟩

def withPC (s : FragmentV1Machine.State) (pc : Addr) : FragmentV1Machine.State :=
  {s with machine := {s.machine with pc}}

@[simp] theorem withPC_mem (s : FragmentV1Machine.State) (pc : Addr) :
    (withPC s pc).machine.mem = s.machine.mem := rfl
@[simp] theorem withPC_initialized (s : FragmentV1Machine.State) (pc : Addr) :
    (withPC s pc).initialized = s.initialized := rfl
@[simp] theorem withPC_entry (s : FragmentV1Machine.State) (pc : Addr) :
    (withPC s pc).entry = s.entry := rfl

theorem savedLinks_withPC (p : Program) (image : Image) (a : EntryInput)
    (s : FragmentV1Machine.State) (pc : Addr) (frames : List Frame) (callers : List Caller) :
    SavedLinkRel p image a (withPC s pc) frames callers = SavedLinkRel p image a s frames callers := by
  induction frames generalizing callers with
  | nil => cases callers <;> rfl
  | cons frame frames ih =>
    cases callers with
    | nil => cases frames <;> rfl
    | cons caller callers => simp only [SavedLinkRel, ih, SlotInitialized, withPC_mem, withPC_initialized, withPC_entry]

/-- The original relation also permits relocation to any matching node with
unchanged cells, descriptors, saved links, raw snapshot and private bytes. -/
theorem stateRel_at_node (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (h : StateRel p image a ir s)
    (node : NodeBoundary) (hn : node ∈ image.nodes) (hf : node.function = ir.frame.function)
    (todo : List Task) (ht : node.source.matches todo) :
    StateRel p image a {ir with todo := todo}
      (withPC s (a.imageBase+BitVec.ofNat 64 node.code.startByte)) := by
  exact {
    entryContract := h.entryContract
    rawEntry := h.rawEntry
    artifactEntry := h.artifactEntry
    placed := h.placed
    extent := h.extent
    snapshot := h.snapshot
    publicMemory := h.publicMemory
    publicInitialized := h.publicInitialized
    current := h.current
    callers := h.callers
    control := ⟨node,hn,hf,ht,rfl⟩
    activeDistinct := h.activeDistinct
    savedLinks := (savedLinks_withPC p image a s _ _ _).symm ▸ h.savedLinks
    savedHost := h.savedHost
    reserved := h.reserved
    constants := h.constants
    frameBase := h.frameBase
    stack := h.stack }

/-- The externally returning safe encoded run has a unique observation, even
if different fuel witnesses are proposed. Earlier external return is forbidden. -/
theorem completion_unique (image : Image) (a : EntryInput) (s : FragmentV1Machine.State)
    (o₁ o₂ : Observation) (h₁ : MachineCompletion image a s o₁)
    (h₂ : MachineCompletion image a s o₂) : o₁ = o₂ := by
  obtain ⟨n, t, hrun, _, hobs, _, _, hexit, _⟩ := h₁
  obtain ⟨m, u, grun, _, gobs, _, _, gexit, _⟩ := h₂
  have hn : Arm64.run n s.machine = some t.machine := by
    have h := congrArg (Option.map FragmentV1Machine.State.machine) hrun
    exact (FragmentV1Machine.run_projection n s).symm.trans h
  have hm : Arm64.run m s.machine = some u.machine := by
    have h := congrArg (Option.map FragmentV1Machine.State.machine) grun
    exact (FragmentV1Machine.run_projection m s).symm.trans h
  have hnm : n = m := by
    rcases Nat.lt_trichotomy n m with h | h | h
    · exact False.elim ((hexit n (by omega) t.machine hn).2 rfl |>.2.2
        ((gexit n (by omega) t.machine hn).1 h))
    · exact h
    · exact False.elim ((gexit m (by omega) u.machine hm).2 rfl |>.2.2
        ((hexit m (by omega) u.machine hm).1 h))
  subst m
  have he : t = u := Option.some.inj (hrun.symm.trans grun)
  subst u
  exact Option.some.inj (hobs.symm.trans gobs)

/-- Static syntax cannot select between two source continuations admitted at
one machine state. This is a necessary consistency condition of the signature. -/
theorem CompileSimulation.observations_agree {compiler : Compiler}
    {certificate : Program → AllocationCandidate → Image → Prop}
    (sim : CompileSimulation compiler certificate) (hc : CheckerSound compiler)
    (he : EncodeRoundTrip compiler) (hp : PlacementSound compiler)
    (p : Program) (candidate : AllocationCandidate) (image : Image) (a : EntryInput)
    (ir₁ ir₂ : Config) (s : FragmentV1Machine.State) (n m : Nat)
    (r₁ r₂ : Result) (o₁ o₂ : Observation)
    (hcompile : compiler.compile_with p candidate = .ok image)
    (hcert : certificate p candidate image)
    (hstate₁ : StateRel p image a ir₁ s) (hstate₂ : StateRel p image a ir₂ s)
    (hrun₁ : run p n ir₁ = r₁) (hrun₂ : run p m ir₂ = r₂)
    (hobs₁ : observeResult a r₁ = some o₁) (hobs₂ : observeResult a r₂ = some o₂)
    (hsafe₁ : AccessSafe p a n ir₁) (hsafe₂ : AccessSafe p a m ir₂) : o₁ = o₂ := by
  exact completion_unique image a s o₁ o₂
    (sim.compile_simulates hc he hp p candidate image a ir₁ s n r₁ o₁
      hcompile hcert hstate₁ hrun₁ hobs₁ hsafe₁)
    (sim.compile_simulates hc he hp p candidate image a ir₂ s m r₂ o₂
      hcompile hcert hstate₂ hrun₂ hobs₂ hsafe₂)

#print axioms stateRel_tail
#print axioms stateRel_at_node
#print axioms completion_unique
#print axioms CompileSimulation.observations_agree
end Validator.Lower.FragmentV1
