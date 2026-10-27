import SInline.RootRelation
import SInline.ProjectionObservations
import SInline.ExtendControl
import SInline.CallerDeclarations
import S4Shape.V2.RootJoint.Read
import S4Shape.V2.RootJoint.PublicSource

-- @ref LLP 0002.003#118-s4-the-route — run existing physical source-read certificates in the real enlarged root frame and retain the old joint StatePair.
namespace SInline.RootRead
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory
open S4Shape.V2.RootJoint
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem source_fetch (source : Source a c)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    Symbolic.FetchSound inlineProgram a d.frame d.state.mem d.state.initialized
      (Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem) := by
  have descriptor := (pair.buffers "b" (by simp)).symm.trans source.2
  have initialized : ∀ i, i < a.n+64 → d.state.initialized (a.source+BitVec.ofNat 64 i) = true := by
    intro i bound
    exact (pair.memory _ (source_public source i bound)).2.symm.trans (Scan.source_initialized source i bound)
  have fetch : Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem =
      Symbolic.byteFetch "b" a.source (a.n+64) d.state.mem := by
    funext buf i field
    unfold Symbolic.byteFetch
    split
    next selected => rw [(pair.memory _ (source_public source i selected.2.2)).1]; rfl
    next absent => rfl
  rw [fetch]
  exact Symbolic.byteFetch_sound inlineProgram a d.frame d.state.mem d.state.initialized "b" (Scan.sourceRegion a)
    descriptor (by rfl) (by rw [RootPath.regions,S4Shape.V2.regions_eq]; exact Scan.sourceRegion_member a)
    (Scan.source_nowrap source) initialized

 theorem source_lengths (source : Source a c)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (name : Name) :
    Symbolic.Sound (Scan.sourceLengths a name) (eval d.frame d.state (.len name)) :=
   variant_source_lengths source pair name

 theorem inputs (old : Inputs (Projection.config S4Shape.V2.shapeRoot.locals.length d) env) : Inputs d env :=
   fun nv member => ProjectionObservations.plain_reads _ _ _ nv.1 _ (old nv member)

 theorem paired_after_read
    (pair : Stages.StatePair a (.header previous) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d) (frameF : t.frame = c.frame) (frameV : u.frame = d.frame)
    (callersV : u.callers = d.callers)
    (readF : ReadEffect RootPhysical.keep c.frame c.state t.state)
    (readV : ReadEffect RootPhysical.keep d.frame d.state u.state) :
    Stages.StatePair a (.header previous) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
  have afterLive : LiveFrame inlineRoot u := RootPhysical.alloc_live live frameV callersV (Hoare.AllocReadEffect.of_read readV)
  refine ⟨?_,?_,Projection.root_live u afterLive,callersV.trans pair.callers,?_,?_⟩
  · intro addr member
    change t.state.mem addr = u.state.mem addr ∧ t.state.initialized addr = u.state.initialized addr
    rw [readF.1.2.1,readF.1.2.2.1,readV.1.2.1,readV.1.2.2.1]
    exact pair.memory addr member
  · intro name member
    change t.frame.buffer name = u.frame.buffer name
    rw [frameF,frameV]
    exact pair.buffers name member
  · intro name member
    have kept := core_kept name member
    have named := RootProjection.stage_names (.header previous) name member
    have afterRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals afterLive.shape name named
    have beforeRead := Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals live.shape name named
    have keptF : t.frame.read t.state name = c.frame.read c.state name := by
      rw [frameF]
      exact readF.1.2.2.2.2.2 name kept
    exact keptF.trans
      ((pair.reads name member).trans (beforeRead.trans
        ((readV.1.2.2.2.2.2 name kept).symm.trans (by rw [frameV] at afterRead; exact afterRead.symm))))
  · change distinct (u.frame.buffers.map (·.name)) = true
    rw [frameV]
    exact pair.bufferDistinct

 theorem execute (a : EntryInput) (c d : Config) (statement : Stmt) (known after : Symbolic.Env)
    (source : Source a c)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d) (inputs : Inputs d known)
    (executed : Physical.readExec a c.state.mem known statement = .ok (after,.normal)) :
    ∃ u, Checked inlineProgram a statement d .normal [] u ∧ u.frame = d.frame ∧
      ReadEffect RootPhysical.keep d.frame d.state u.state ∧ Symbolic.Agrees u.frame u.state after := by
  have extended := ExtendControl.read S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    RootPhysical.keep (Scan.sourceLengths a) (Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem)
    statement known after .normal executed
  obtain ⟨u,checked,frame,effect,agree,_⟩ := Symbolic.execControlRead_sound inlineProgram a statement d
    live.shape live.distinct (agrees_of_inputs inputs) (source_lengths source pair) (source_fetch source pair) extended
  exact ⟨u,checked,frame,effect,agree⟩

 theorem core_pair
    (pair : Stages.StatePair a (.header previous) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (frameF : t.frame = c.frame) (frameV : u.frame = d.frame)
    (liveV : LiveFrame inlineRoot u) (callersV : u.callers = d.callers)
    (memoryF : t.state.mem = c.state.mem) (memoryV : u.state.mem = d.state.mem)
    (initF : t.state.initialized = c.state.initialized) (initV : u.state.initialized = d.state.initialized)
    (inputsF : Inputs t (RootPhysical.env a s count)) (inputsV : Inputs u (RootPhysical.env a s count)) :
    Stages.StatePair a (.header previous) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
   have core := EofPair.inputs_core inputsF inputsV
   refine ⟨?_,?_,Projection.root_live u liveV,callersV.trans pair.callers,?_,?_⟩
   · intro addr member
     change t.state.mem addr = u.state.mem addr ∧ t.state.initialized addr = u.state.initialized addr
     rw [memoryF,memoryV,initF,initV]
     exact pair.memory addr member
   · intro name member
     change t.frame.buffer name = u.frame.buffer name
     rw [frameF,frameV]
     exact pair.buffers name member
   · intro name member
     exact (core name member).trans (Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals
       liveV.shape name (RootProjection.stage_names (.header previous) name member)).symm
   · change distinct (u.frame.buffers.map (·.name)) = true
     rw [frameV]
     exact pair.bufferDistinct

 theorem source_view (source : Source a c)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    Ident.Primitive.VSource a d := by
   refine ⟨?_,(pair.buffers "b" (by simp)).symm.trans source.2,?_⟩
   · rw [Ident.Primitive.interface.contract]
     exact contract_of_public source pair.memory
   · intro i bound
     exact (pair.memory _ (source_public source i bound)).2.symm.trans (Scan.source_initialized source i bound)

#print axioms execute
#print axioms paired_after_read
end SInline.RootRead
