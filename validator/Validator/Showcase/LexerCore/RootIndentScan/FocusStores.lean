import Validator.Showcase.LexerCore.RootIndentScan.StoreEffect

/-!
[inferred] The store zipper carries a byte-state model and the original local
footprint. Each atomic write uses the already proved Level lookup.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked stores leading to the actual emission call.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def focusStoresRun (a : EntryInput) (readonly : List Name) :=
  Hoare.Symbolic.execTracked (Hoare.storeAtom (levelsLookup a) levelLengths)
    LaserFragment.fn_935.locals readonly levelLengths

theorem checked_from_stores (h : Hoare.Checked lexerS3 a stmt c .normal [] t) :
    Checked lexerS3 a stmt c .normal [] t := by
  rcases h with ⟨n,segment,safe,immutable⟩
  cases segment with
  | normal steps todo callers => exact ⟨n,.normal steps todo callers,safe,immutable⟩

theorem focus_stores_prefix (a : EntryInput) (c : Config) (route : Focus) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (todo : c.todo = .stmt stmt :: rest) (agree : Agrees c.frame c.state env)
    (ran : focusRun (focusStoresRun a readonly) levelLengths route stmt rest (env,c.state) =
      .ok ((env',model),tasks)) :
    ∃ t, Prefix a c t ∧ t.todo = tasks ∧
      Hoare.StoreRelation c readonly t.frame t.state model ∧ Agrees t.frame t.state env' := by
  let Rel := Hoare.StoreRelation c readonly
  have execute : ∀ env env' stmt d,
      LiveFrame LaserFragment.fn_935 d → Agrees d.frame d.state env.1 → Rel d.frame d.state env.2 →
      (∀ n, Sound (levelLengths n) (eval d.frame d.state (.len n))) →
      focusStoresRun a readonly env stmt = .ok (env',none) →
      ∃ t, Checked lexerS3 a stmt d .normal [] t ∧ t.frame = d.frame ∧
        LiveFrame LaserFragment.fn_935 t ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
    intro env env' stmt d dlive dagree rel lens ran
    obtain ⟨t,checked,frame,afterRel,afterAgree⟩ := Hoare.execStores_sound lexerS3 a c (levelsLookup a)
      (levels_lookup_sound a c buffers) d dlive.shape dlive.distinct dagree rel lens ran
    have checked' := checked_from_stores checked
    have callers : t.callers = d.callers := by cases checked'.segment; assumption
    exact ⟨t,checked',frame,live_of_store live afterRel (by simpa only [callers] using dlive.callers),afterRel,afterAgree⟩
  obtain ⟨t,walked,todo,afterLive,rel,afterAgree⟩ := focus_sound a (focusStoresRun a readonly)
    levelLengths Rel execute route stmt rest (env,c.state) (env',model) tasks c live agree
    (Hoare.storeRelation_refl c readonly) (level_lengths_sound buffers) todo ran
  exact ⟨t,walked,todo,rel,afterAgree⟩

theorem stores_prefix (a : EntryInput) (c : Config) (stmt : Stmt) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (todo : c.todo = .stmt stmt :: rest) (agree : Agrees c.frame c.state env)
    (ran : focusStoresRun a readonly (env,c.state) stmt = .ok ((env',model),none)) :
    ∃ t, Prefix a c t ∧ t.todo = rest ∧
      Hoare.StoreRelation c readonly t.frame t.state model ∧ Agrees t.frame t.state env' := by
  let base := {c with todo := rest}
  obtain ⟨t,checked,frame,rel,afterAgree⟩ := Hoare.execStores_sound (env := (env,c.state)) (env' := (env',model)) lexerS3 a c (levelsLookup a)
    (levels_lookup_sound a c buffers) base live.shape live.distinct agree
    (Hoare.storeRelation_refl c readonly) (level_lengths_sound buffers) ran
  have checked' := checked_from_stores checked
  have walked := Prefix.checked checked' frame
  have start : {base with todo := .stmt stmt :: base.todo} = c := Split.restore_todo todo
  have afterTodo : t.todo = rest := by cases checked'.segment; assumption
  exact ⟨t,by simpa only [start] using walked,afterTodo,rel,afterAgree⟩

#print axioms focus_stores_prefix
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
