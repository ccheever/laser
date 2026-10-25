import Validator.Showcase.LexerCore.ScanQuotedColor.Ready

/-!
[inferred] Compose the shared prefix and skip identifier and decimal classification.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual routing continuations before quoted/color branches.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem prefix_route (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available byte : Nat) (rest : List Task)
    (ready : BodyReady a initial current start finish cursor available rest c)
    (selected : QuotedColor byte) (byteEq : byteAt a c.state.mem cursor = byte) :
    ∃ t, Path a initial start finish {c with todo := .stmt body :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Held t byte cursor finish initial.base ∧
      t.todo = .stmt quoteChoice :: commitTasks (marker finish cursor rest) := by
  have originalTodo := ready.2.2.2.2.2.2.2.2
  obtain ⟨r,p0,l0,i0,h0,t0⟩ := front_column a c initial current start finish cursor available byte rest ready selected byteEq
  let r1 : Stmt := .seq vendorSetup (.seq (.seq route classification) increment)
  let r2 : Stmt := .seq (.seq route classification) increment
  let d1 := {r with todo := .stmt r1 :: .stmt emission :: c.todo}
  have q1 : Path a initial start finish r d1 := seq_path l0 t0
  let d2 := {r with todo := .stmt vendorSetup :: .stmt r2 :: .stmt emission :: c.todo}
  have q2 : Path a initial start finish d1 d2 := seq_path (Split.live_todo l0 _) rfl
  let v := {r with todo := .stmt r2 :: .stmt emission :: c.todo}
  have arguments : Inputs v (routingEnv byte cursor) := by
    intro nv hn
    simp only [routingEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl
    · exact h0 ("c@1484",u8 byte) (by simp [Held])
    · exact i0.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
  obtain ⟨u,pv,lv,iv,ev,localV,agreeV⟩ := scalar_kept a v vendorSetup initial current
    start finish cursor available (Split.live_todo l0 _) i0 arguments (vendor_run selected)
  have qv : Path a initial start finish d2 u := checked_path pv ev (by simp)
  have hu : Held u byte cursor finish initial.base := held_of_local h0 ev.1 localV
  have tu : u.todo = .stmt r2 :: .stmt emission :: c.todo := by cases pv.segment <;> assumption
  let d3 := {u with todo := .stmt (.seq route classification) :: .stmt increment :: .stmt emission :: c.todo}
  have q3 : Path a initial start finish u d3 := seq_path lv tu
  let d4 := {u with todo := .stmt route :: commitTasks c.todo}
  have q4 : Path a initial start finish d3 d4 := seq_path (Split.live_todo lv _) rfl
  have routeInputs' : Inputs d4 (vendorEnv byte cursor) := by
    apply inputs_of_agrees agreeV
    intro nv hn
    -- The environment has distinct names, so its own supplied reads agree.
    simp only [vendorEnv,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl
  obtain ⟨s,ps,ls,is,es,localS,agreeS,ts⟩ := enter_test a d4 initial current start finish cursor available
    (commitTasks c.todo) (Split.live_todo lv _) iv routeInputs'
    (identifier_prep_run selected) (identifier_test selected) (by rfl)
  have hs : Held s byte cursor finish initial.base := held_of_local hu es.1 localS
  have decimalInputs : Inputs s [("c@1484",u8 byte)] := by
    intro nv hn
    simp only [List.mem_singleton] at hn
    subst nv
    exact hs ("c@1484",u8 byte) (by simp [Held])
  obtain ⟨t,pt,lt,it,et,localT,agreeT,tt⟩ := enter_test a s initial current start finish cursor available
    (commitTasks c.todo) ls is decimalInputs (decimal_prep_run (cursor := cursor) selected) (decimal_test selected)
    (by rw [←decimal_shape]; exact ts)
  refine ⟨t,p0.trans (q1.trans (q2.trans (qv.trans (q3.trans (q4.trans (ps.trans pt)))))),lt,it,
    held_of_local hs et.1 localT,?_⟩
  change t.todo = .stmt quoteChoice :: commitTasks c.todo at tt
  rw [originalTodo] at tt
  exact tt

#print axioms prefix_route
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
