import S4Shape.V2.Prep.ScanQuotedPrimitives
import Validator.Showcase.LexerCore.ScanQuotedColor.Step

-- @ref LLP 0002.003#118-s4-the-route — transport S3's call-free and at-only quoted/color executions with prefix coverage.
namespace S4Shape.Callee.ScanCoverage.Quoted
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c t : Config} {initial current : LexState}
  {start finish cursor next available : Nat} {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary

theorem finish_route
    (origin : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (path : Path accept a initial start finish c t) (live : LiveFrame LaserFragment.fn_934 t)
    (after : ScanInvariant a t initial current start finish next available)
    (held : Held t byte cursor finish initial.base)
    (checked : CoreRules.Checked lexerS3 a stmt base exit values t)
    (kindBound : kind ≤ 41)
    (result : (exit = .normal ∧ values = [] ∧ cursor < next ∧
        t.frame.read t.state "kind@1773" = .ok (u32 kind)) ∨
      ∃ code, exit = .returned ∧ values = [u32 code] ∧ 3 ≤ code ∧ code ≤ 7)
    (normalTodo : exit = .normal → t.todo = commitTasks (marker finish cursor rest))
    (commit : Commit.CommitCovered accept a initial start finish available) :
    ∃ u, Path accept a initial start finish c u ∧
      (Failure a initial start finish available u ∨ Advanced a initial start finish cursor available rest u) := by
  rcases result with ⟨rfl,rfl,advance,kindRead⟩ | ⟨code,rfl,rfl,lower,upper⟩
  · have candidate := invariant_candidate origin after flags bounds held live advance kindBound kindRead
    obtain ⟨u,tail,inv,flags',endRead,todo⟩ := commit c t current cursor next kind current.depth rest candidate (normalTodo rfl)
    exact ⟨u,path.trans tail,Or.inr ⟨completedToken current kind current.depth,next,inv,flags',endRead,todo,advance⟩⟩
  · have failure : Failure a initial start finish available t := by
      cases checked.segment with
      | returned hp pending scope value => exact ⟨current,next,code,_,_,after,flags,lower,upper,pending,value⟩
    exact ⟨t,path,Or.inl failure⟩


theorem quoted_string_step (a : EntryInput)
    (initial : LexState) (start finish available : Nat)
    (commit : Commit.CommitCovered accept a initial start finish available) :
    RoutingCovered accept a (fun byte => byte = 34) initial start finish available := by
  intro c current cursor rest ready byteEq
  obtain ⟨r,prefixPath,liveR,invR,heldR,todoR⟩ := prefix_route (ordinary := ordinary) a c initial current
    start finish cursor available 34 rest ready (Or.inl rfl) byteEq
  have byteRead : Inputs r [("c@1484",u8 34)] := by
    intro nv hm
    simp only [List.mem_singleton] at hm
    subst nv
    exact heldR ("c@1484",u8 34) (by simp [Held])
  obtain ⟨q,selected,liveQ,invQ,effectQ,localQ,agreeQ,todoQ⟩ := enter_test (ordinary := ordinary) (conditionCode := testExpr quoteChoice) (flag := true) a r initial current
    start finish cursor available (commitTasks (marker finish cursor rest)) liveR invR byteRead
    (quote_choice_run (byte := 34)) (by rfl) (by rw [←quote_shape]; exact todoR)
  have heldQ : Held q 34 cursor finish initial.base := held_of_local heldR effectQ.1 localQ
  let base := {q with todo := commitTasks (marker finish cursor rest)}
  have arguments : Inputs base [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro nv hm
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hm
    rcases hm with rfl | rfl
    · exact invQ.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
    · exact heldQ ("end@1289",u64 finish) (by simp [Held])
  obtain ⟨t,exit,values,next,arm,frame,reads,liveT,advance,bound,cursorRead,result⟩ := quote_arm_checked a base cursor finish
    invQ.1 (Split.live_todo liveQ _) arguments ready.2.2.2.2.2.1 invQ.2.2.2.2.2.2.1
  have effect : Effect LaserFragment.fn_934 base t (fun _ => False) := effect_of_read
    (Split.live_todo liveQ base.todo) frame (quote_scope arm) (read_restrict reads (by
      intro name hn
      rw [scan_readonly] at hn
      exact List.mem_append_left _ hn))
  have armPath : Path accept a initial start finish q t := by
    have path := Path.of_noAllocation ordinary
      (ScanSplit.Quoted.checked_path (initial := initial) (start := start) (finish := finish) arm effect (by simp)) reads.1.1
    have shape : q.todo = .stmt quoteArm :: commitTasks (marker finish cursor rest) := todoQ
    simpa only [base,Split.restore_todo shape] using path
  have beforePath := prefixPath.trans (selected.trans armPath)
  rcases result with ⟨rfl,rfl,kindRead⟩ | ⟨rfl,returned⟩
  · have candidate := read_candidate invQ ready.2.2.1.1 ready.2.2.2.1 heldQ liveT frame reads
      advance bound (by decide : 3 ≤ 41) cursorRead kindRead
    have todo : t.todo = commitTasks (marker finish cursor rest) := by cases arm.segment <;> assumption
    obtain ⟨u,committed,invU,flagsU,endU,todoU⟩ := commit q t current cursor next 3 current.depth rest candidate todo
    exact ⟨u,beforePath.trans committed,Or.inr ⟨completedToken current 3 current.depth,next,invU,flagsU,endU,todoU,advance⟩⟩
  · have afterInv := invariant_of_read_cursor invQ frame reads (by
      intro name hn; exact List.mem_append_left _ hn) (by omega) bound cursorRead
    have failure : Failure a initial start finish available t := by
      rcases returned with rfl | rfl
      · cases arm.segment with
        | returned hp pending scope value =>
          exact ⟨current,next,4,_,_,afterInv,ready.2.2.1.1,by decide,by decide,pending,value⟩
      · cases arm.segment with
        | returned hp pending scope value =>
          exact ⟨current,next,5,_,_,afterInv,ready.2.2.1.1,by decide,by decide,pending,value⟩
    exact ⟨t,beforePath,Or.inl failure⟩


theorem color_step (a : EntryInput) (helpers : HelperSummaries a)
    (initial : LexState) (start finish available : Nat)
    (commit : Commit.CommitCovered accept a initial start finish available) :
    RoutingCovered accept a (fun byte => byte = 35) initial start finish available := by
  intro c current cursor rest ready byteEq
  obtain ⟨r,prefixPath,liveR,invR,heldR,todoR⟩ := prefix_route (ordinary := ordinary) a c initial current
    start finish cursor available 35 rest ready (Or.inr (Or.inr rfl)) byteEq
  have byteR : Inputs r [("c@1484",u8 35)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldR ("c@1484",u8 35) (by simp [Held])
  obtain ⟨q,pq,liveQ,invQ,effQ,localQ,agreeQ,todoQ⟩ := enter_test (ordinary := ordinary)
    (conditionCode := testExpr quoteChoice) (flag := false) a r initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveR invR byteR (quote_choice_run (byte := 35)) (by rfl)
    (by rw [←quote_shape]; exact todoR)
  have heldQ : Held q 35 cursor finish initial.base := held_of_local heldR effQ.1 localQ
  have byteQ : Inputs q [("c@1484",u8 35)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldQ ("c@1484",u8 35) (by simp [Held])
  obtain ⟨s,ps,liveS,invS,effS,localS,agreeS,todoS⟩ := enter_test (ordinary := ordinary)
    (conditionCode := testExpr templateChoice) (flag := false) a q initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveQ invQ byteQ (template_choice_run (byte := 35)) (by rfl)
    (by rw [←template_shape]; exact todoQ)
  have heldS : Held s 35 cursor finish initial.base := held_of_local heldQ effS.1 localS
  have byteS : Inputs s [("c@1484",u8 35)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact heldS ("c@1484",u8 35) (by simp [Held])
  obtain ⟨v,pv,liveV,invV,effV,localV,agreeV,todoV⟩ := enter_test (ordinary := ordinary)
    (conditionCode := testExpr colorChoice) (flag := true) a s initial current start finish cursor available
    (commitTasks (marker finish cursor rest)) liveS invS byteS color_choice_run (by rfl)
    (by rw [←color_shape]; exact todoS)
  have heldV : Held v 35 cursor finish initial.base := held_of_local heldS effV.1 localV
  let base := {v with todo := commitTasks (marker finish cursor rest)}
  obtain ⟨t,exit,values,next,arm,path,liveT,invT,heldT,result,normalTodo⟩ :=
    color_arm_checked (ordinary := ordinary) a helpers base initial current start finish cursor available 35
      (Split.live_todo liveV _) invV heldV ready.2.2.2.2.2.1
  have armPath : Path accept a initial start finish v t := by
    have shape : v.todo = .stmt colorArm :: commitTasks (marker finish cursor rest) := todoV
    simpa only [base,Split.restore_todo shape] using path
  obtain ⟨u,tail,done⟩ := finish_route (ordinary := ordinary) (commit := commit) invV ready.2.2.1.1 ready.2.2.2.1 armPath liveT invT heldT
    arm (by decide : 5 ≤ 41) result normalTodo
  exact ⟨u,prefixPath.trans (pq.trans (ps.trans (pv.trans tail))),done⟩



#print axioms quoted_string_step
#print axioms color_step
end S4Shape.Callee.ScanCoverage.Quoted
