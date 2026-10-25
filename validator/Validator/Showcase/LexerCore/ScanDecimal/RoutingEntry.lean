import Validator.Showcase.LexerCore.ScanDecimal.Entry
import Validator.Showcase.LexerCore.ScanDecimal.Dispatch

/-!
[inferred] Follow the exact vendor and identifier continuations into the digit
arm. Only the later classification/emission suffix is delegated to CommitCorrect.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked decimal dispatch.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem enter_decimal (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (rest : List Task)
    (ready : ScanSplit.BodyReady a initial current start finish cursor available rest c)
    (digit : digitByte (byteAt a c.state.mem cursor) = true) :
    ∃ t, ScanSplit.Path a initial start finish {c with todo := .stmt Scan.body :: c.todo} t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      t.todo = .stmt arm :: ScanSplit.commitTasks c.todo ∧ t.state.mem = c.state.mem ∧
      Inputs t (numberEnv cursor cursor finish ++ [("bad_col@1360",u32 (cursor-initial.base+1))]) := by
  have bounds := invariant_bounds ready.2.1
  obtain ⟨p,prefixPath,pLive,pInv,pTodo,pMem,pKnown⟩ :=
    prefix_to_right a c initial current start finish cursor available rest ready digit
  let vendorRest : Stmt := .seq (.seq ScanSplit.route ScanSplit.classification) ScanSplit.increment
  let outer := {p with todo := .stmt (.seq ScanSplit.vendorSetup vendorRest) :: .stmt ScanSplit.emission :: c.todo}
  have outerPath : ScanSplit.Path a initial start finish p outer := split_seq pLive (by
    simpa only [ScanSplit.body_tail_shape,vendorRest] using pTodo)
  let entry := {p with todo := .stmt ScanSplit.vendorSetup :: .stmt vendorRest :: .stmt ScanSplit.emission :: c.todo}
  have entryPath : ScanSplit.Path a initial start finish outer entry := split_seq (Split.live_todo pLive _) rfl
  have vendorInputs : Inputs entry [("c@1484",u8 (byteAt a c.state.mem cursor)),("i@1393",u64 cursor)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact pKnown _ (by simp)
  obtain ⟨ve,vendorRun,vendorRead,vendorByte,vendorI⟩ :=
    vendor_certificate a p.state.mem cursor (byteAt a c.state.mem cursor) (by omega) digit
  obtain ⟨v,vendorPath,vLive,vTodo,vFrame,vEffect,vAgree⟩ := number_stage
    (initial := initial) (start := start) (finish := finish)
    (c := entry) (Split.live_todo pLive _) pInv.1 rfl vendorInputs vendorRun
  have vSource : Source a v := Scan.source_of_read pInv.1 vFrame vEffect
  let pair := {v with todo := .stmt (.seq ScanSplit.route ScanSplit.classification) :: .stmt ScanSplit.increment :: .stmt ScanSplit.emission :: c.todo}
  have pairPath : ScanSplit.Path a initial start finish v pair := split_seq vLive vTodo
  let routeEntry := {v with todo := .stmt ScanSplit.route :: ScanSplit.commitTasks c.todo}
  have routePath : ScanSplit.Path a initial start finish pair routeEntry := split_seq (Split.live_todo vLive _) rfl
  have routeInputs : Inputs routeEntry [("c@1484",u8 (byteAt a c.state.mem cursor)),
      ("i@1393",u64 cursor),("vendor@1684",u64 cursor)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact vAgree _ _ vendorByte
    · exact vAgree _ _ vendorI
    · exact vAgree _ _ vendorRead
  obtain ⟨re,routeRun,routeFlag,routeByte,routeI⟩ :=
    identifier_prep_certificate a v.state.mem cursor (byteAt a c.state.mem cursor) (by omega) digit
  obtain ⟨r,selectedPath,rLive,rTodo,rFrame,rEffect,rAgree⟩ := select_stage
    (initial := initial) (start := start) (finish := finish)
    (c := routeEntry) (Split.live_todo vLive _) vSource
    (prep := setup ScanSplit.route) (cond := test ScanSplit.route)
    (yes := yes ScanSplit.route) (no := LaserFragment.stmt_934_0) rfl routeInputs routeRun
    (by simpa only [route_test,Symbolic.eval] using routeFlag)
  have rSource : Source a r := Scan.source_of_read vSource rFrame rEffect
  have digitInputs : Inputs r [("c@1484",u8 (byteAt a c.state.mem cursor)),("i@1393",u64 cursor)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact rAgree _ _ routeByte
    · exact rAgree _ _ routeI
  obtain ⟨de,digitRun,digitFlag,digitI⟩ :=
    digit_prep_certificate a r.state.mem cursor (byteAt a c.state.mem cursor) digit
  obtain ⟨t,digitPath,tLive,tTodo,tFrame,tEffect,tAgree⟩ := select_stage
    (initial := initial) (start := start) (finish := finish)
    rLive rSource (prep := setup LaserFragment.stmt_934_0) (cond := test LaserFragment.stmt_934_0)
    (yes := arm) (no := otherwise LaserFragment.stmt_934_0) rTodo digitInputs digitRun
    (by simpa only [numeric_test,Symbolic.eval] using digitFlag)
  have vf : v.frame = p.frame := vFrame
  have rf : r.frame = v.frame := rFrame
  have vr : ReadEffect numberKeep v.frame v.state r.state := rEffect
  rw [vf] at vr
  have rt : ReadEffect numberKeep r.frame r.state t.state := tEffect
  rw [rf,vf] at rt
  have combined : ReadEffect numberKeep p.frame p.state t.state := vEffect.trans (vr.trans rt)
  have fullFrame : t.frame = p.frame := tFrame.trans (rFrame.trans vFrame)
  have tInv := invariant_after_read pInv fullFrame combined number_readonly
    (Nat.le_refl _) bounds.2.1 (tAgree _ _ digitI)
  have carry : Inputs p [("begin@1610",u64 cursor),("end@1289",u64 finish),
      ("bad_col@1360",u32 (cursor-initial.base+1))] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact pKnown _ (by simp)
  have finalCarry := preserved_inputs fullFrame combined carry (by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> simp [numberKeep,Scan.scanReadonly])
  refine ⟨t,prefixPath.trans (outerPath.trans (entryPath.trans (vendorPath.trans
    (pairPath.trans (routePath.trans (selectedPath.trans digitPath)))))),tLive,tInv,tTodo,
    combined.1.2.1.trans pMem,?_⟩
  intro nv member
  simp only [numberEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl) | rfl
  · exact tAgree _ _ digitI
  · exact finalCarry _ (by simp)
  · exact finalCarry _ (by simp)
  · exact finalCarry _ (by simp)

#print axioms enter_decimal
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
