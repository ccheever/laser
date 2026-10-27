import SInline.RootLevelRead
import SInline.RootRecordResources
import Validator.Showcase.LexerCore.RootIndentScan.FocusStores

-- @ref LLP 0002.003#118-s4-the-route — the literal store zipper uses the same checked Level addresses and caller-local footprint.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem level_lookup_success (run : levelsLookup a name i field = .ok (b,fld,addr)) :
    Recovery.lookup a name i field = .ok (b,fld,addr) := by
  unfold levelsLookup at run
  split at run
  next inside =>
    rcases inside with ⟨rfl,index⟩
    split at run
    next selected =>
      subst field
      cases run
      simp [Recovery.lookup,Recovery.recordLookup,Recovery.areaBuffer,Recovery.areaLayout,Recovery.levelLayout,
        index,LevelField.field,levelAddress,levelsRegion,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    next selected =>
      split at run
      next attr =>
        subst field
        cases run
        simp [Recovery.lookup,Recovery.recordLookup,Recovery.areaBuffer,Recovery.areaLayout,Recovery.levelLayout,
          index,LevelField.field,levelAddress,levelsRegion,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
      next absent => contradiction
  next absent => contradiction

theorem variant_levels_lookup (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    Hoare.StoreLookupSound inlineProgram a d.frame (levelsLookup a) := by
  have sound := (RootRecordResources.lookup buffers pair).stores
  exact ⟨fun st buf idx field i b fld addr evaluated run => sound.address st buf idx field i b fld addr evaluated (level_lookup_success run),
    fun st buf i field b fld addr site run => sound.allowed st buf i field b fld addr site (level_lookup_success run),
    fun st buf i field b fld addr value run typed => sound.immutable st buf i field b fld addr value (level_lookup_success run) typed⟩

theorem variant_store_effect {writes : Addr → Prop} (a : EntryInput) (c t : Config) (model : Showcase.FragmentV1.State)
    (live : LiveFrame inlineRoot c) (callers : t.callers = c.callers)
    (rel : Hoare.StoreRelation c readonly t.frame t.state model)
    (protectedNames : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ readonly)
    (bytes : Hoare.ByteEffect writes c.state model) : Effect inlineRoot c t writes := by
  let virtual := {t with state := {t.state with mem := c.state.mem, initialized := c.state.initialized,accesses := c.state.accesses}}
  have localEffect : LocalEffect c.frame readonly c.state virtual.state := by
    simpa only [LocalEffect,Hoare.LocalEffect,virtual,rel.1] using rel.2.1
  have pureEffect := effect_of_local (after := virtual) live rel.1 callers
    (localEffect.restrict protectedNames)
  rcases pureEffect with ⟨frame,callers,next,fresh,_,_,cells,params,_⟩
  rcases bytes with ⟨outside,initialized,delta,access,covered⟩
  refine ⟨frame,callers,next,fresh,?_,?_,cells,params,delta,?_,covered⟩
  · intro addr notWritten
    simpa only [rel.2.2.1,rel.2.2.2.1] using outside addr notWritten
  · intro addr old
    rw [rel.2.2.2.1]
    exact initialized addr old
  · exact rel.2.2.2.2.trans access

theorem variant_live_of_store (live : LiveFrame inlineRoot c)
    (rel : Hoare.StoreRelation c readonly t.frame t.state model)
    (callers : ∀ caller ∈ t.callers, callRank inlineRoot.name < callRank caller.frame.function) :
    LiveFrame inlineRoot t := by
  have sameNext : t.state.nextCell = c.state.nextCell := rel.2.1.1
  refine ⟨by simpa only [rel.1] using live.function,by simpa only [rel.1] using live.results,
    by simpa only [rel.1] using live.shape,by simpa only [rel.1] using live.distinct,?_,
    by simpa only [rel.1] using live.roots,?_,callers⟩
  · intro b member
    simpa only [rel.1,sameNext] using live.bounds b (by simpa only [rel.1] using member)
  · intro cell bound
    rw [rel.2.1.2.2.2.2.1 cell (by
      intro b member
      have := (live.bounds b (by simpa only [rel.1] using member)).1
      omega)]
    exact live.fresh cell (by omega)
def focusStoresRunV (a : EntryInput) (readonly : List Name) :=
  Hoare.Symbolic.execTracked (Hoare.storeAtom (levelsLookup a) levelLengths)
    inlineRoot.locals readonly levelLengths

theorem variant_checked_from_stores (h : Hoare.Checked inlineProgram a stmt c .normal [] t) :
    Checked inlineProgram a stmt c .normal [] t := by
  rcases h with ⟨n,segment,safe,immutable⟩
  cases segment with
  | normal steps todo callers => exact ⟨n,.normal steps todo callers,safe,immutable⟩

theorem variant_focus_stores_prefix (a : EntryInput) (c : Config) (route : Focus) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame inlineRoot c) (buffers : RootBuffers a geometry) (pair : Stages.StatePair a stage geometry (Projection.config S4Shape.V2.shapeRoot.locals.length c))
    (todo : c.todo = .stmt stmt :: rest) (agree : Agrees c.frame c.state env)
    (ran : focusRun (focusStoresRunV a readonly) levelLengths route stmt rest (env,c.state) =
      .ok ((env',model),tasks)) :
    ∃ t, RootFocus.Prefix a c t ∧ t.todo = tasks ∧
      Hoare.StoreRelation c readonly t.frame t.state model ∧ Agrees t.frame t.state env' := by
  let Rel := Hoare.StoreRelation c readonly
  have execute : ∀ env env' stmt d,
      LiveFrame inlineRoot d → Agrees d.frame d.state env.1 → Rel d.frame d.state env.2 →
      (∀ n, Sound (levelLengths n) (eval d.frame d.state (.len n))) →
      focusStoresRunV a readonly env stmt = .ok (env',none) →
      ∃ t, Checked inlineProgram a stmt d .normal [] t ∧ t.frame = d.frame ∧
        LiveFrame inlineRoot t ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
    intro env env' stmt d dlive dagree rel lens ran
    obtain ⟨t,checked,frame,afterRel,afterAgree⟩ := Hoare.execStores_sound inlineProgram a c (levelsLookup a)
      (variant_levels_lookup buffers pair) d dlive.shape dlive.distinct dagree rel lens ran
    have checked' := variant_checked_from_stores checked
    have callers : t.callers = d.callers := by cases checked'.segment; assumption
    exact ⟨t,checked',frame,variant_live_of_store live afterRel (by simpa only [callers] using dlive.callers),afterRel,afterAgree⟩
  obtain ⟨t,walked,todo,afterLive,rel,afterAgree⟩ := RootFocus.focus_sound a (focusStoresRunV a readonly)
    levelLengths Rel execute route stmt rest (env,c.state) (env',model) tasks c live agree
    (Hoare.storeRelation_refl c readonly) (variant_level_lengths (d := c) buffers pair) todo ran
  exact ⟨t,walked,todo,rel,afterAgree⟩

theorem variant_stores_prefix (a : EntryInput) (c : Config) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame inlineRoot c) (buffers : RootBuffers a geometry) (pair : Stages.StatePair a stage geometry (Projection.config S4Shape.V2.shapeRoot.locals.length c))
    (todo : c.todo = .stmt stmt :: rest) (agree : Agrees c.frame c.state env)
    (ran : focusStoresRunV a readonly (env,c.state) stmt = .ok ((env',model),none)) :
    ∃ t, RootFocus.Prefix a c t ∧ t.todo = rest ∧
      Hoare.StoreRelation c readonly t.frame t.state model ∧ Agrees t.frame t.state env' := by
  let base := {c with todo := rest}
  obtain ⟨t,checked,frame,rel,afterAgree⟩ := Hoare.execStores_sound (env := (env,c.state)) (env' := (env',model)) inlineProgram a c (levelsLookup a)
    (variant_levels_lookup buffers pair) base live.shape live.distinct agree
    (Hoare.storeRelation_refl c readonly) (variant_level_lengths (d := c) buffers pair) ran
  have checked' := variant_checked_from_stores checked
  have walked := RootFocus.Prefix.checked checked' frame
  have start : {base with todo := .stmt stmt :: base.todo} = c := Split.restore_todo todo
  have afterTodo : t.todo = rest := by cases checked'.segment; assumption
  exact ⟨t,by simpa only [start] using walked,afterTodo,rel,afterAgree⟩

#print axioms variant_focus_stores_prefix
end SInline.RootIndentation
