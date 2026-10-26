import S4Shape.V2.RootJoint.PhysicalCode
import Validator.Showcase.LexerCore.Rules.ControlRead

-- @ref LLP 0002.003#118-s4-the-route — run physical-line read certificates on the paired initialized public source.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem source_public (source : Source a c) (i : Nat) (bound : i < a.n+64) :
    Public a (a.source+BitVec.ofNat 64 i) :=
  ⟨Scan.sourceRegion a,Scan.sourceRegion_member a,(by change BufferRole.source ≠ .frames; decide),
    (by change "b" ≠ "$image"; decide),
    region_offset_contains _ (Scan.source_nowrap source) i bound⟩

theorem variant_source_fetch (source : Source a c) (pair : Stages.StatePair a stage c d) :
    Symbolic.FetchSound shapeProgram a d.frame d.state.mem d.state.initialized
      (Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem) := by
  have descriptor := (pair.buffers "b" (by simp)).symm.trans source.2
  have initialized : ∀ i, i < a.n+64 → d.state.initialized (a.source+BitVec.ofNat 64 i) = true := by
    intro i bound
    rw [←(pair.memory _ (source_public source i bound)).2]
    exact Scan.source_initialized source i bound
  have fetch : Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem =
      Symbolic.byteFetch "b" a.source (a.n+64) d.state.mem := by
    funext buf i field
    unfold Symbolic.byteFetch
    split
    next selected => rw [(pair.memory _ (source_public source i selected.2.2)).1]
    next absent => rfl
  rw [fetch]
  exact Symbolic.byteFetch_sound shapeProgram a d.frame d.state.mem d.state.initialized "b" (Scan.sourceRegion a)
    descriptor (by rfl) (by rw [regions_eq]; exact Scan.sourceRegion_member a) (Scan.source_nowrap source) initialized

theorem variant_source_lengths (source : Source a c) (pair : Stages.StatePair a stage c d) (name : Name) :
    Symbolic.Sound (Scan.sourceLengths a name) (eval d.frame d.state (.len name)) := by
  intro v supplied
  unfold Scan.sourceLengths at supplied
  split at supplied
  next equal =>
    subst name
    cases supplied
    have descriptor := (pair.buffers "b" (by simp)).symm.trans source.2
    simp [eval,descriptor,Scan.source_length_bound source,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]
  next different => contradiction

theorem core_kept (name : Name) (member : name ∈ Stages.coreNames) : name ∈ RootPhysical.keep := by
  simp only [Stages.coreNames,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [RootPhysical.keep,LexState.names]

theorem paired_after_read (pair : Stages.StatePair a (.header previous) c d)
    (frameF : t.frame = c.frame) (frameV : u.frame = d.frame)
    (callersV : u.callers = d.callers)
    (readF : ReadEffect RootPhysical.keep c.frame c.state t.state)
    (readV : ReadEffect RootPhysical.keep d.frame d.state u.state) :
    Stages.StatePair a (.header previous) t u := by
  refine ⟨?_,?_,RootPhysical.alloc_live pair.live frameV callersV (Hoare.AllocReadEffect.of_read readV),
    callersV.trans pair.callers,?_,?_⟩
  · intro addr member
    rw [readF.1.2.1,readF.1.2.2.1,readV.1.2.1,readV.1.2.2.1]
    exact pair.memory addr member
  · intro name member
    rw [frameF,frameV]
    exact pair.buffers name member
  · intro name member
    have kept := core_kept name member
    rw [frameF,frameV]
    exact (readF.1.2.2.2.2.2 name kept).trans
      ((pair.reads name member).trans (readV.1.2.2.2.2.2 name kept).symm)
  · rw [frameV]
    exact pair.bufferDistinct

theorem variant_read (a : EntryInput) (c d : Config) (statement : Stmt) (known after : Symbolic.Env)
    (source : Source a c) (pair : Stages.StatePair a stage c d)
    (inputs : Inputs d known)
    (executed : Physical.readExec a c.state.mem known statement = .ok (after,.normal)) :
    ∃ u, Checked shapeProgram a statement d .normal [] u ∧ u.frame = d.frame ∧
      ReadEffect RootPhysical.keep d.frame d.state u.state ∧ Symbolic.Agrees u.frame u.state after := by
  obtain ⟨u,checked,frame,effect,agree,_⟩ := Symbolic.execControlRead_sound shapeProgram a statement d
    pair.live.shape pair.live.distinct (agrees_of_inputs inputs)
    (variant_source_lengths source pair) (variant_source_fetch source pair) executed
  exact ⟨u,checked,frame,effect,agree⟩

end S4Shape.V2.RootJoint
