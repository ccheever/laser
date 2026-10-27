import SInline.Ident.Loop

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — realize one complete identifier loop with its nearest break and preserved caller homes.
namespace SInline.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

noncomputable def loopAtom (loop : Stmt) (cursor startName limitName : Name) (start limit result : Nat)
    (env : Hoare.Symbolic.Env × Unit) (stmt : Stmt) : EvalM ((Hoare.Symbolic.Env × Unit) × Flow) := by
  classical
  exact if stmt = loop ∧ Hoare.Symbolic.read env.1 cursor = .ok (u64 start) ∧
      Hoare.Symbolic.read env.1 startName = .ok (u64 start) ∧
      Hoare.Symbolic.read env.1 limitName = .ok (u64 limit) then
    .ok (([(cursor,u64 result),(startName,u64 start),(limitName,u64 limit)],()),.normal)
  else .error "identifier loop entry mismatch"

theorem loopAtom_noReturn (loop : Stmt) (cursor startName limitName : Name) (start limit result : Nat)
    (env env' : Hoare.Symbolic.Env × Unit) (stmt : Stmt) (vs : List Value) :
    loopAtom loop cursor startName limitName start limit result env stmt ≠ .ok (env',.returned vs) := by
  unfold loopAtom
  split <;> intro impossible <;> cases impossible

structure Model (before : Config) (frame : Frame) (state : State) (_ : Unit) : Prop where
  frame_eq : frame = before.frame
  effects : AllocReadEffect callerReadonly before.frame before.state state

theorem weaken_effect (h : AllocReadEffect readonly f s t) (included : ∀ n ∈ smaller, n ∈ readonly) :
    AllocReadEffect smaller f s t :=
  ⟨h.grows,h.memory,h.initialized,h.outside,fun n hn => h.params n (included n hn),h.fresh,h.reads⟩

theorem loop_realization (a : EntryInput) (before : Config) (start limit result : Nat)
    (context : RangeContext a before) (lower : start ≤ limit) (upper : limit ≤ a.n)
    (stop : FirstStop (fun i => identAdmit a before.state.mem i limit) start limit result) :
    Realization inlineProgram a before.callers identLocals rangeProtected (sourceLengths a)
      (loopAtom rangeLoop (names "i@857") (names "start@811") (names "limit@824") start limit result)
      (Model before) where
  localUpdate := by
    intro f s t model effect prior
    refine ⟨prior.frame_eq,prior.effects.trans ?_⟩
    rw [←prior.frame_eq]
    exact weaken_effect (AllocReadEffect.localUpdate effect) (fun n hn => List.mem_append_left _ hn)
  atomic := by
    intro stmt env env' flow c shape distinct agree model scope lens run
    unfold loopAtom at run
    split at run
    next facts =>
      rcases facts with ⟨rfl,readCursor,readStart,readLimit⟩
      cases run
      have frame : c.frame = before.frame := model.frame_eq
      have currentContext : RangeContext a c := context.of_alloc frame scope model.effects
      have current : RangeFrame a start limit c start := by
        refine ⟨currentContext,?_⟩
        intro pair member
        simp only [rangeEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
        rcases member with rfl | rfl | rfl
        · exact agree _ _ readCursor
        · exact agree _ _ readStart
        · exact agree _ _ readLimit
      obtain ⟨last,endpoint,checked,frame',effect,lastFacts,lastStop⟩ := range_loop_exact c current lower upper
      have same : endpoint = result := by
        apply first_stop_unique (fun i => identAdmit a before.state.mem i limit)
        · simpa only [model.effects.memory] using lastStop
        · exact stop
      subst endpoint
      refine ⟨last,checked,frame',⟨frame'.trans frame,?_⟩,?_,trivial⟩
      · exact model.effects.trans (by rw [←frame]; exact weaken_effect effect (fun n hn => List.mem_append_left _ hn))
      · exact Simple.agrees_of_inputs lastFacts.inputs
    next different => contradiction

#print axioms loop_realization
end SInline.Ident
