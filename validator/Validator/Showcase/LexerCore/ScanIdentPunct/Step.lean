import Validator.Showcase.LexerCore.ScanIdentPunct.FrontPath
import Validator.Showcase.LexerCore.ScanIdentPunct.VendorPath
import Validator.Showcase.LexerCore.ScanIdentPunct.IdentifierPath
import Validator.Showcase.LexerCore.ScanIdentPunct.NonIdentifier
import Validator.Showcase.LexerCore.ScanIdentPunct.PunctPath

/-!
[inferred] The owned identifier/vendor and punctuation paths use only the
explicit commit callback and the already-proved helper summaries.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — complete identifier and punctuation routing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit
open Hoare.CoreRules Scan IdentPunct
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem identifier_punctuation_step (a : EntryInput) (helpers : HelperSummaries a)
    (commit : CommitCorrect a) : RoutingCorrect a IdentifierPunctuation := by
  intro c initial current start finish cursor available rest ready selector
  have oldReady := ready
  rcases ready with ⟨live,inv,flags,bounds,endRead,inside,nonspace,noncomment,oldTodo⟩
  let byte := c.state.mem (a.source+BitVec.ofNat 64 cursor)
  obtain ⟨p,pFront,pLive,pInv,pCarry,pTodo⟩ := front_path a helpers c initial current start finish cursor available rest oldReady
  let routedTail := Stmt.seq (.seq route classification) increment
  let leftTail := Stmt.seq vendorSetup routedTail
  have tailShape : bodyRightTail = .seq leftTail emission := rfl
  have p0 := seq_path a p initial start finish leftTail emission c.todo pLive
    (by simpa only [tailShape] using pTodo)
  let p0c := { p with todo := .stmt leftTail::.stmt emission::c.todo }
  have p1 := seq_path a p0c initial start finish vendorSetup routedTail (.stmt emission::c.todo)
    (Split.live_todo pLive _) rfl
  let p1c := { p with todo := .stmt vendorSetup::.stmt routedTail::.stmt emission::c.todo }
  obtain ⟨q,vendor,pVendor,qLive,qInv,qCarry,qVendor,vendorLower,vendorBound,qTodo⟩ := vendor_path a helpers p1c initial current
    start finish cursor available (cursor-initial.base+1) byte (.stmt routedTail::.stmt emission::c.todo)
      (Split.live_todo pLive _) pInv pCarry rfl
  have p2 := seq_path a q initial start finish (.seq route classification) increment (.stmt emission::c.todo) qLive qTodo
  let q0 := { q with todo := .stmt (.seq route classification)::.stmt increment::.stmt emission::c.todo }
  have p3 := seq_path a q0 initial start finish route classification (.stmt increment::.stmt emission::c.todo)
    (Split.live_todo qLive _) rfl
  let q1 := { q with todo := .stmt route::.stmt classification::.stmt increment::.stmt emission::c.todo }
  have inputs : Inputs q1 [("c@1484",.bits .w8 byte),("vendor@1684",u64 vendor),("i@1393",u64 cursor)] := by
    intro nv hm; simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact qCarry ("c@1484",.bits .w8 byte) (by simp [carry])
    · exact qVendor ("vendor@1684",u64 vendor) (by simp)
    · exact qInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
  have finishBound : finish ≤ a.n := inv.2.2.2.2.2.2.1
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  obtain ⟨env,exec,has⟩ := identifier_test_exec byte vendor cursor (by omega) (by omega)
  have test : Symbolic.eval env Symbolic.noLengths (.local "$shortCircuitResult63") = .ok (.bool (identifierFlag byte vendor cursor)) :=
    has ("$shortCircuitResult63",.bool (identifierFlag byte vendor cursor)) (by simp)
  let xs : Env := [("vendor@1684",u64 vendor),("kind@1773",u32 0)]
  obtain ⟨r,pSelect,rLive,rInv,rCarry,rAgree,rTodo⟩ := select_carried a q1 initial current start finish cursor available
    (cursor-initial.base+1) byte xs identifierPrep (.local "$shortCircuitResult63") identifierBody nonIdentifier
    (identifierFlag byte vendor cursor) (commitTasks (marker finish cursor rest)) _ env
    (Split.live_todo qLive _) qInv (qCarry.join qVendor) inputs
    (by
      change q1.todo = .stmt routeCode::commitTasks (marker finish cursor rest)
      dsimp only [q1,routeCode,commitTasks]
      rw [oldTodo])
    (by simp [Avoids,argsExtra,extra,xs,identifierPrep_shape]) exec test
  have prefixPath := pFront.trans p0
  have prefixPath := prefixPath.trans p1
  have prefixPath := prefixPath.trans pVendor
  have prefixPath := prefixPath.trans p2
  have prefixPath := prefixPath.trans p3
  have prefixPath := prefixPath.trans pSelect
  by_cases selected : identifierFlag byte vendor cursor = true
  · have rByte : byteAt a r.state.mem cursor = byte.toNat := by
      exact (path_byte (c := { c with todo := .stmt body::c.todo }) inv.1 prefixPath cursor (by omega)).trans rfl
    obtain ⟨t,path,advanced⟩ := identifier_path a helpers commit r initial current start finish cursor available vendor byte rest
      rLive rInv flags.1 bounds rCarry.append.1 rCarry.append.2 inside vendorBound rByte selected
      (by simpa only [selected,ite_true] using rTodo)
    exact ⟨t,prefixPath.trans path,Or.inr advanced⟩
  · have no : identifierFlag byte vendor cursor = false := Bool.eq_false_iff.mpr selected
    obtain ⟨s,path,sLive,sInv,sCarry,sTodo⟩ := nonidentifier_path a r initial current start finish cursor available
      (cursor-initial.base+1) byte (commitTasks (marker finish cursor rest)) rLive rInv rCarry.append.1 selector
      (by simpa only [no,Bool.false_eq_true,ite_false] using rTodo)
    obtain ⟨t,pPunct,result⟩ := punctuation_path a helpers commit s initial current start finish cursor available byte rest
      sLive sInv flags.1 bounds inside sCarry sTodo
    exact ⟨t,prefixPath.trans (path.trans pPunct),result⟩

#print axioms identifier_punctuation_step
end Validator.Showcase.FragmentV1.Lexer.ScanSplit
