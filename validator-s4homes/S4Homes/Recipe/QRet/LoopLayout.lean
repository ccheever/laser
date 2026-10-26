import S4Homes.Recipe.QRet.LoopViews

/-!
[observed] S3 while-builder views instantiated with the actual configured
recipeStatement and recipeExpression builders. These facts inspect no machine state.
-- @ref LLP 0002.003#118-s4-the-route — locate configured test, body and break labels.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem statement_finish {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {stmt : Stmt} {input output : BuildState}
    (h : (recipeStatement ctx path exits continuation stmt).run input = .ok ((), output)) :
    ∃ before, output.items.reverse = before ++ [.label (labelAt (input.fresh+1))] := by
  have hr := statement_body_run h
  rw [StateT.run_bind] at hr
  obtain ⟨pair, _, finalRun⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  have finalEq : output = {middle with items := .label (labelAt (input.fresh+1)) :: middle.items} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  exact ⟨middle.items.reverse, by simp [finalEq]⟩

private theorem bind_unit {first : Build Unit} {next : Build Unit} {input output : BuildState}
    (h : (do first; next).run input = .ok ((), output)) :
    ∃ middle, first.run input = .ok ((), middle) ∧ next.run middle = .ok ((), output) := by
  rw [StateT.run_bind] at h
  obtain ⟨pair, hf, hn⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨value, middle⟩
  cases value
  exact ⟨middle, hf, hn⟩

theorem seq_layout {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {first second : Stmt} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.seq first second)).run {fresh} = .ok ((), output)) :
    ∃ firstOut secondFresh secondOut,
      (recipeStatement ctx (path++[0]) exits (.statement second) first).run {fresh := fresh+2} = .ok ((), firstOut) ∧
      (recipeStatement ctx (path++[1]) exits continuation second).run {fresh := secondFresh} = .ok ((), secondOut) ∧
      output.items.reverse = [.label (labelAt fresh)] ++ firstOut.items.reverse ++ secondOut.items.reverse ++ [.label (labelAt (fresh+1))] ∧
      (∀ node ∈ firstOut.nodes, node ∈ output.nodes) ∧
      (∀ node ∈ secondOut.nodes, node ∈ output.nodes) := by
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  obtain ⟨firstEnd, firstRun, rest⟩ := bind_unit hr
  obtain ⟨secondEnd, secondRun, finalRun⟩ := bind_unit rest
  obtain ⟨firstOut, firstIsolated, firstEq⟩ := isolate (tail_statement _ _ _ _ _) firstRun
  obtain ⟨secondOut, secondIsolated, secondEq⟩ := isolate (tail_statement _ _ _ _ _) secondRun
  have finalEq : output = {secondEnd with items := .label (labelAt (fresh+1)) :: secondEnd.items} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  refine ⟨firstOut, firstEnd.fresh, secondOut, firstIsolated, secondIsolated, ?_, ?_, ?_⟩
  · simp [finalEq, secondEq, firstEq, appendTail, prefixState, List.reverse_append, List.append_assoc]
  · intro node member; simp [finalEq, secondEq, firstEq, appendTail, member]
  · intro node member; simp [finalEq, secondEq, appendTail, member]

theorem ite_layout {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep yes no : Stmt} {condition : Expr} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.ite prep condition yes no)).run {fresh} = .ok ((), output)) :
    ∃ prepOut exprItems yesFresh yesOut noFresh noOut,
      (recipeStatement ctx (path++[0]) exits (.branch condition yes no) prep).run {fresh := fresh+5} = .ok ((), prepOut) ∧
      (recipeStatement ctx (path++[2]) exits continuation yes).run {fresh := yesFresh} = .ok ((), yesOut) ∧
      (recipeStatement ctx (path++[3]) exits continuation no).run {fresh := noFresh} = .ok ((), noOut) ∧
      output.items.reverse = [.label (labelAt fresh)] ++ prepOut.items.reverse ++
        [.label (labelAt (fresh+2))] ++ exprItems ++ [.compareBranch .x64 false 0 (labelAt (fresh+3))] ++
        yesOut.items.reverse ++ [.branch false (labelAt (fresh+4)), .label (labelAt (fresh+3))] ++
        noOut.items.reverse ++ [.label (labelAt (fresh+4)), .label (labelAt (fresh+1))] ∧
      (∀ node ∈ prepOut.nodes, node ∈ output.nodes) ∧
      (∀ node ∈ yesOut.nodes, node ∈ output.nodes) ∧
      (∀ node ∈ noOut.nodes, node ∈ output.nodes) ∧
      branchSymbolic ctx path exits condition yes no fresh ∈ output.nodes := by
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  let initial := {prefixState ctx path exits (.ite prep condition yes no) {fresh} with fresh := fresh+5}
  change (do
    recipeStatement ctx (path++[0]) exits (.branch condition yes no) prep
    iteTail ctx path exits continuation condition yes no (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+1))).run initial = .ok ((), output) at hr
  obtain ⟨prepEnd, prepRun, tailRun⟩ := bind_unit hr
  obtain ⟨prepOut, prepIsolated, prepEq⟩ := isolate (tail_statement _ _ _ _ _) prepRun
  let tested : BuildState := {prepEnd with
    items := .label (labelAt (fresh+2)) :: prepEnd.items
    nodes := branchSymbolic ctx path exits condition yes no fresh :: prepEnd.nodes}
  change (do
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 (labelAt (fresh+3)))
    recipeStatement ctx (path++[2]) exits continuation yes
    emit (.branch false (labelAt (fresh+4)))
    mark (labelAt (fresh+3))
    recipeStatement ctx (path++[3]) exits continuation no
    mark (labelAt (fresh+4))
    mark (labelAt (fresh+1))).run tested = .ok ((), output) at tailRun
  obtain ⟨exprEnd, exprRun, tailRun⟩ := bind_unit tailRun
  obtain ⟨exprOut, _, exprEq⟩ := isolate (tail_expression _ _ _) exprRun
  change (do
    recipeStatement ctx (path++[2]) exits continuation yes
    emit (.branch false (labelAt (fresh+4)))
    mark (labelAt (fresh+3))
    recipeStatement ctx (path++[3]) exits continuation no
    mark (labelAt (fresh+4))
    mark (labelAt (fresh+1))).run {exprEnd with items := .compareBranch .x64 false 0 (labelAt (fresh+3)) :: exprEnd.items} = .ok ((), output) at tailRun
  obtain ⟨yesEnd, yesRun, tailRun⟩ := bind_unit tailRun
  obtain ⟨yesOut, yesIsolated, yesEq⟩ := isolate (tail_statement _ _ _ _ _) yesRun
  change (do
    recipeStatement ctx (path++[3]) exits continuation no
    mark (labelAt (fresh+4))
    mark (labelAt (fresh+1))).run {yesEnd with items := .label (labelAt (fresh+3)) :: .branch false (labelAt (fresh+4)) :: yesEnd.items} = .ok ((), output) at tailRun
  obtain ⟨noEnd, noRun, finalRun⟩ := bind_unit tailRun
  obtain ⟨noOut, noIsolated, noEq⟩ := isolate (tail_statement _ _ _ _ _) noRun
  have finalEq : output = {noEnd with items := .label (labelAt (fresh+1)) :: .label (labelAt (fresh+4)) :: noEnd.items} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  refine ⟨prepOut, exprOut.items.reverse, exprEnd.fresh, yesOut, yesEnd.fresh, noOut,
    prepIsolated, yesIsolated, noIsolated, ?_, ?_, ?_, ?_, ?_⟩
  · simp [finalEq, noEq, yesEq, exprEq, prepEq, initial, tested, appendTail, prefixState, List.reverse_append, List.append_assoc]
  · intro node member; simp [finalEq, noEq, yesEq, exprEq, prepEq, tested, appendTail, member]
  · intro node member; simp [finalEq, noEq, yesEq, appendTail, member]
  · intro node member; simp [finalEq, noEq, appendTail, member]
  · simp [finalEq, noEq, yesEq, exprEq, tested, appendTail]

theorem while_layout {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    ∃ prepOut exprItems bodyFresh bodyOut,
      (recipeStatement ctx (path++[1]) {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
        (.loopTest prep condition ann body) prep).run {fresh := fresh+7} = .ok ((), prepOut) ∧
      (recipeStatement ctx (path++[3]) {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
        (.loopNext prep condition ann body) body).run {fresh := bodyFresh} = .ok ((), bodyOut) ∧
      output.items.reverse = [.label (labelAt fresh), .label (labelAt (fresh+2))] ++ prepOut.items.reverse ++
        [.label (labelAt (fresh+3))] ++ exprItems ++
        [.compareBranch .x64 false 0 (labelAt (fresh+5)), .label (labelAt (fresh+6))] ++
        bodyOut.items.reverse ++ [.label (labelAt (fresh+4)), .branch false (labelAt (fresh+2)),
          .label (labelAt (fresh+5)), .label (labelAt (fresh+1))] ∧
      (∀ node ∈ prepOut.nodes, node ∈ output.nodes) ∧
      (∀ node ∈ bodyOut.nodes, node ∈ output.nodes) ∧
      testSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      nextSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      breakSymbolic ctx path exits ann fresh ∈ output.nodes := by
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  let initial : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  change (do
    recipeStatement ctx (path++[1]) {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
      (.loopTest prep condition ann body) prep
    whileAfterPrep ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run initial = .ok ((), output) at hr
  obtain ⟨prepEnd, prepRun, tailRun⟩ := bind_unit hr
  obtain ⟨prepOut, prepIsolated, prepEq⟩ := isolate (tail_statement _ _ _ _ _) prepRun
  let tested : BuildState := {prepEnd with
    items := .label (labelAt (fresh+3)) :: prepEnd.items
    nodes := testSymbolic ctx path exits prep condition ann body fresh :: prepEnd.nodes}
  change (do recipeExpression ctx 0 condition; afterLoopCondition ctx path exits prep condition ann body fresh).run tested = .ok ((), output) at tailRun
  obtain ⟨exprEnd, exprRun, tailRun⟩ := bind_unit tailRun
  obtain ⟨exprOut, _, exprEq⟩ := isolate (tail_expression _ _ _) exprRun
  let bodied : BuildState := {exprEnd with
    items := .label (labelAt (fresh+6)) :: .compareBranch .x64 false 0 (labelAt (fresh+5)) :: exprEnd.items}
  change (do
    recipeStatement ctx (path++[3]) {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
      (.loopNext prep condition ann body) body
    whileFinal ctx path exits prep condition ann body fresh).run bodied = .ok ((), output) at tailRun
  obtain ⟨bodyEnd, bodyRun, finalRun⟩ := bind_unit tailRun
  obtain ⟨bodyOut, bodyIsolated, bodyEq⟩ := isolate (tail_statement _ _ _ _ _) bodyRun
  have finalEq : output = {bodyEnd with
    items := .label (labelAt (fresh+1)) :: .label (labelAt (fresh+5)) :: .branch false (labelAt (fresh+2)) ::
      .label (labelAt (fresh+4)) :: bodyEnd.items
    nodes := breakSymbolic ctx path exits ann fresh :: nextSymbolic ctx path exits prep condition ann body fresh :: bodyEnd.nodes} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  refine ⟨prepOut, exprOut.items.reverse, exprEnd.fresh, bodyOut, prepIsolated, bodyIsolated, ?_, ?_, ?_, ?_, ?_, ?_⟩
  · simp [finalEq, bodyEq, bodied, exprEq, prepEq, tested, initial, appendTail, List.reverse_append, List.append_assoc]
  · intro node member; simp [finalEq, bodyEq, bodied, exprEq, prepEq, tested, appendTail, member]
  · intro node member; simp [finalEq, bodyEq, appendTail, member]
  · simp [finalEq, bodyEq, bodied, exprEq, tested, appendTail]
  · simp [finalEq]
  · simp [finalEq]


#print axioms while_layout
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
