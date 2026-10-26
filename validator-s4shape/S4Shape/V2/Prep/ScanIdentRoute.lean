import S4Shape.V2.Prep.ScanIdentPunctuation

-- @ref LLP 0002.003#118-s4-the-route — retain call coverage through the frozen identifier and punctuation route without changing S3's executions or contracts.
namespace S4Shape.Callee.ScanCoverage.Ident
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
variable {accept : Config → Prop}
variable (ordinary : ∀ point, ¬ Relevant point → accept point)
include ordinary

theorem nonidentifier_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (selector : IdentifierPunctuation byte.toNat)
    (todo : c.todo = .stmt nonIdentifier::rest) :
    ∃ t, Path accept a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad) ∧
      t.todo = .stmt punctuationBody::rest := by
  have input : Inputs c [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact carried ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env,exec,test⟩ := digit_false_exec byte selector.1
  obtain ⟨p,path,pLive,pInv,pCarry,pAgree,pTodo⟩ := route_select (ordinary := ordinary) a c initial current start finish cursor available bad byte
    digitPrep (.local "$shortCircuitResult78") decimalIgnored afterDigit false rest _ env live inv carried input
    (by simpa only [nonIdentifier_shape] using todo) (by simp [Avoids,extra,digitPrep_shape]) exec test
  have pInput : Inputs p [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact pCarry ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env1,exec1,test1⟩ := quote_false_exec byte selector.2.1
  obtain ⟨q,path1,qLive,qInv,qCarry,qAgree,qTodo⟩ := route_select (ordinary := ordinary) a p initial current start finish cursor available bad byte
    quotePrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209")))
    quotedIgnored afterQuote false rest _ env1 pLive pInv pCarry pInput
    (by simpa only [Bool.false_eq_true,ite_false,afterDigit_shape] using pTodo) (by simp [Avoids,extra,quotePrep_shape]) exec1 test1
  have qInput : Inputs q [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact qCarry ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env2,exec2,test2⟩ := template_false_exec byte selector.2.2.1
  obtain ⟨r,path2,rLive,rInv,rCarry,rAgree,rTodo⟩ := route_select (ordinary := ordinary) a q initial current start finish cursor available bad byte
    templatePrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256")))
    templateIgnored afterTemplate false rest _ env2 qLive qInv qCarry qInput
    (by simpa only [Bool.false_eq_true,ite_false,afterQuote_shape] using qTodo) (by simp [Avoids,extra,templatePrep_shape]) exec2 test2
  have rInput : Inputs r [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact rCarry ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env3,exec3,test3⟩ := color_false_exec byte selector.2.2.2
  obtain ⟨t,path3,tLive,tInv,tCarry,tAgree,tTodo⟩ := route_select (ordinary := ordinary) a r initial current start finish cursor available bad byte
    colorPrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272")))
    colorIgnored punctuationBody false rest _ env3 rLive rInv rCarry rInput
    (by simpa only [Bool.false_eq_true,ite_false,afterTemplate_shape] using rTodo) (by simp [Avoids,extra,colorPrep_shape]) exec3 test3
  exact ⟨t,path.trans (path1.trans (path2.trans path3)),tLive,tInv,tCarry,
    by simpa only [Bool.false_eq_true,ite_false] using tTodo⟩


theorem covered (a : EntryInput) (helpers : HelperSummaries a)
    (initial : LexState) (start finish available : Nat)
    (admit : ∀ which, SizeAdmission accept a (endpointSizeHelper which))
    (commit : Commit.CommitCovered accept a initial start finish available) :
    RoutingCovered accept a IdentifierPunctuation initial start finish available := by
  intro c current cursor rest ready selector
  have oldReady := ready
  rcases ready with ⟨live,inv,flags,bounds,endRead,inside,nonspace,noncomment,oldTodo⟩
  let byte := c.state.mem (a.source+BitVec.ofNat 64 cursor)
  obtain ⟨p,pFront,pLive,pInv,pCarry,pTodo⟩ := front_path (ordinary := ordinary) a helpers c initial current start finish cursor available rest oldReady
  let routedTail := Stmt.seq (.seq route classification) increment
  let leftTail := Stmt.seq vendorSetup routedTail
  have tailShape : bodyRightTail = .seq leftTail emission := rfl
  have p0 := seq_path (ordinary := ordinary) a p initial start finish leftTail emission c.todo pLive
    (by simpa only [tailShape] using pTodo)
  let p0c := { p with todo := .stmt leftTail::.stmt emission::c.todo }
  have p1 := seq_path (ordinary := ordinary) a p0c initial start finish vendorSetup routedTail (.stmt emission::c.todo)
    (Split.live_todo pLive _) rfl
  let p1c := { p with todo := .stmt vendorSetup::.stmt routedTail::.stmt emission::c.todo }
  obtain ⟨q,vendor,pVendor,qLive,qInv,qCarry,qVendor,vendorLower,vendorBound,qTodo⟩ := vendor_path (ordinary := ordinary) (admit := admit) a helpers p1c initial current
    start finish cursor available (cursor-initial.base+1) byte (.stmt routedTail::.stmt emission::c.todo)
      (Split.live_todo pLive _) pInv pCarry rfl
  have p2 := seq_path (ordinary := ordinary) a q initial start finish (.seq route classification) increment (.stmt emission::c.todo) qLive qTodo
  let q0 := { q with todo := .stmt (.seq route classification)::.stmt increment::.stmt emission::c.todo }
  have p3 := seq_path (ordinary := ordinary) a q0 initial start finish route classification (.stmt increment::.stmt emission::c.todo)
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
  have test : CoreRules.Symbolic.eval env CoreRules.Symbolic.noLengths (.local "$shortCircuitResult63") = .ok (.bool (identifierFlag byte vendor cursor)) :=
    has ("$shortCircuitResult63",.bool (identifierFlag byte vendor cursor)) (by simp)
  let xs : CoreRules.Symbolic.Env := [("vendor@1684",u64 vendor),("kind@1773",u32 0)]
  obtain ⟨r,pSelect,rLive,rInv,rCarry,rAgree,rTodo⟩ := select_carried (ordinary := ordinary) a q1 initial current start finish cursor available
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
      exact (ScanSplit.IdentPunct.path_byte (c := { c with todo := .stmt body::c.todo }) inv.1 prefixPath.forget cursor (by omega)).trans rfl
    obtain ⟨t,path,advanced⟩ := identifier_path (ordinary := ordinary) (admit := admit) (commit := commit) a helpers r initial current start finish cursor available vendor byte rest
      rLive rInv flags.1 bounds rCarry.append.1 rCarry.append.2 inside vendorBound rByte selected
      (by simpa only [selected,ite_true] using rTodo)
    exact ⟨t,prefixPath.trans path,Or.inr advanced⟩
  · have no : identifierFlag byte vendor cursor = false := Bool.eq_false_iff.mpr selected
    obtain ⟨s,path,sLive,sInv,sCarry,sTodo⟩ := nonidentifier_path (ordinary := ordinary) a r initial current start finish cursor available
      (cursor-initial.base+1) byte (commitTasks (marker finish cursor rest)) rLive rInv rCarry.append.1 selector
      (by simpa only [no,Bool.false_eq_true,ite_false] using rTodo)
    obtain ⟨t,pPunct,result⟩ := punctuation_path (ordinary := ordinary) (commit := commit) a helpers s initial current start finish cursor available byte rest
      sLive sInv flags.1 bounds inside sCarry sTodo
    exact ⟨t,prefixPath.trans (path.trans pPunct),result⟩

#print axioms covered

end S4Shape.Callee.ScanCoverage.Ident
