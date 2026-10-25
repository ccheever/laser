import S4Homes.R3.Control.Shape

/-!
[observed] Adapted from S3 Simulation.Statements builder proofs, using the
configured S4 recipes and executable allocator item representation.
-- @ref LLP 0002.003#118-s4-the-route — reuse control structure while changing home recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def iteTail (ctx : S4Homes.Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (condition : Expr) (yes no : Stmt) (branchLabel noLabel joinLabel finish : Label) : Build Unit := do
  mark branchLabel
  S4Homes.addNode ctx (path++[1]) (.branch condition yes no) branchLabel noLabel exits
  S4Homes.expression ctx 0 condition
  emit (.compareBranch .x64 false 0 noLabel)
  S4Homes.statement ctx (path++[2]) exits continuation yes
  emit (.branch false joinLabel)
  mark noLabel
  S4Homes.statement ctx (path++[3]) exits continuation no
  mark joinLabel
  mark finish

theorem tail_iteTail (ctx : S4Homes.Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (condition : Expr) (yes no : Stmt) (branchLabel noLabel joinLabel finish : Label) :
    Tail (iteTail ctx path exits continuation condition yes no branchLabel noLabel joinLabel finish) := by
  unfold iteTail
  repeat' (first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))

theorem ite_roots {ctx : S4Homes.Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep yes no : Stmt} {condition : Expr} {fresh : Nat} {output : BuildState}
    (h : (S4Homes.statement ctx path exits continuation (.ite prep condition yes no)).run {fresh} = .ok ((), output)) :
    rootSymbolic ctx path exits (.ite prep condition yes no) fresh ∈ output.nodes ∧
      rootSymbolic ctx (path++[0]) exits prep (fresh+5) ∈ output.nodes ∧
      ∃ rest, output.items.reverse = .label (labelAt fresh) :: .label (labelAt (fresh+5)) :: rest := by
  have parent := (statement_root h).1
  let prepared := {prefixState ctx path exits (.ite prep condition yes no) {fresh} with fresh := fresh+5}
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (do
    S4Homes.statement ctx (path++[0]) exits (.branch condition yes no) prep
    iteTail ctx path exits continuation condition yes no
      (labelAt (fresh+2)) (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))).run prepared =
      .ok ((), output) at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, hp, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  obtain ⟨child, rest, hi⟩ := statement_root hp
  have suffix := tail_iteTail ctx path exits continuation condition yes no
    (labelAt (fresh+2)) (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))
  obtain ⟨last, _, he⟩ := isolate suffix ht
  refine ⟨parent, ?_, rest++last.items.reverse, ?_⟩
  · simp only [prepared] at child
    simp [he, appendTail, child]
  · simp [he, appendTail, hi, prepared, prefixState, List.reverse_append]

def headSymbolic (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[0], .loopHead prep condition ann body, labelAt (fresh+2), labelAt (fresh+3),
    exits.returned, exits.broken, exits.continued⟩

def whileTail (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  S4Homes.statement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
  mark testLabel
  S4Homes.addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  S4Homes.expression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  S4Homes.statement ctx (path++[3]) inner (.loopNext prep condition ann body) body
  mark nextLabel
  S4Homes.addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel inner
  emit (.branch false headLabel)
  mark breakLabel
  S4Homes.addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits
  mark finish

theorem tail_whileTail (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) :
    Tail (whileTail ctx path exits prep condition ann body headLabel testLabel nextLabel breakLabel bodyLabel finish) := by
  unfold whileTail
  repeat' (first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))

theorem while_roots {ctx : S4Homes.Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (S4Homes.statement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    rootSymbolic ctx path exits (.while prep condition ann body) fresh ∈ output.nodes ∧
      headSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      ∃ rest, output.items.reverse = .label (labelAt fresh) :: .label (labelAt (fresh+2)) :: rest := by
  have parent := (statement_root h).1
  let headed : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
    (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run headed =
      .ok ((), output) at hr
  have suffix := tail_whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
    (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))
  obtain ⟨last, _, he⟩ := isolate suffix hr
  refine ⟨parent, ?_, last.items.reverse, ?_⟩
  · simp [he, appendTail, headed]
  · simp [he, appendTail, headed, List.reverse_append]

#print axioms ite_roots
#print axioms while_roots
end Validator.Lower.FragmentV1.S4Homes.R3.Control

namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def whileAfterPrep (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  mark testLabel
  S4Homes.addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  S4Homes.expression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  S4Homes.statement ctx (path++[3]) inner (.loopNext prep condition ann body) body
  mark nextLabel
  S4Homes.addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel inner
  emit (.branch false headLabel)
  mark breakLabel
  S4Homes.addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits
  mark finish

theorem tail_whileAfterPrep (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) :
    Tail (whileAfterPrep ctx path exits prep condition ann body headLabel testLabel nextLabel breakLabel bodyLabel finish) := by
  unfold whileAfterPrep
  repeat' (first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))

def prepSymbolic (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (fresh : Nat) : SymbolicNode :=
  rootSymbolic ctx (path++[1])
    {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)} prep (fresh+7)

theorem while_prep_roots {ctx : S4Homes.Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (S4Homes.statement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    headSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      prepSymbolic ctx path exits prep fresh ∈ output.nodes ∧
      ∃ rest, output.items.reverse = .label (labelAt fresh) :: .label (labelAt (fresh+2)) ::
        .label (labelAt (fresh+7)) :: rest := by
  have header := (while_roots h).2.1
  let headed : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  let inner : Exits := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (do
    S4Homes.statement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
    whileAfterPrep ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run headed =
      .ok ((), output) at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, hp, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  obtain ⟨child, rest, hi⟩ := statement_root hp
  have suffix := tail_whileAfterPrep ctx path exits prep condition ann body
    (labelAt (fresh+2)) (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+5))
    (labelAt (fresh+6)) (labelAt (fresh+1))
  obtain ⟨last, _, he⟩ := isolate suffix ht
  refine ⟨header, ?_, rest++last.items.reverse, ?_⟩
  · simp only [headed] at child
    simpa only [prepSymbolic, inner] using (show rootSymbolic ctx (path++[1]) inner prep (fresh+7) ∈ output.nodes from by simp [he, appendTail, child])
  · simp [he, appendTail, hi, headed, List.reverse_append]

#print axioms while_prep_roots
end Validator.Lower.FragmentV1.S4Homes.R3.Control

namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def whileBeforeNext (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel _nextLabel breakLabel bodyLabel : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  S4Homes.statement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
  mark testLabel
  S4Homes.addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  S4Homes.expression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  S4Homes.statement ctx (path++[3]) inner (.loopNext prep condition ann body) body

def nextSymbolic (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[4], .loopNext prep condition ann body, labelAt (fresh+4), labelAt (fresh+5),
    exits.returned, labelAt (fresh+5), labelAt (fresh+2)⟩

def breakSymbolic (ctx : S4Homes.Context) (path : List Nat) (exits : Exits) (ann : LoopAnn) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[5], .loopBreak ann, labelAt (fresh+5), labelAt (fresh+5),
    exits.returned, exits.broken, exits.continued⟩

def whileFinal (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : Build Unit := do
  let inner := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  mark (labelAt (fresh+4))
  S4Homes.addNode ctx (path++[4]) (.loopNext prep condition ann body) (labelAt (fresh+4)) (labelAt (fresh+5)) inner
  emit (.branch false (labelAt (fresh+2)))
  mark (labelAt (fresh+5))
  S4Homes.addNode ctx (path++[5]) (.loopBreak ann) (labelAt (fresh+5)) (labelAt (fresh+5)) exits
  mark (labelAt (fresh+1))

theorem while_next_roots {ctx : S4Homes.Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (S4Homes.statement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    headSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      nextSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      ∃ before, output.items.reverse = before ++ .label (labelAt (fresh+4)) ::
        .branch false (labelAt (fresh+2)) :: .label (labelAt (fresh+5)) :: .label (labelAt (fresh+1)) :: [] := by
  have header := (while_roots h).2.1
  let headed : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
    (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run headed =
      .ok ((), output) at hr
  have factor : whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1)) = (do
    whileBeforeNext ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6))
    whileFinal ctx path exits prep condition ann body fresh) := by
    simp only [whileTail, whileBeforeNext, whileFinal, bind_assoc]
  rw [factor] at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, _, finalRun⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  have outputEq : output = {middle with
      items := .label (labelAt (fresh+1)) :: .label (labelAt (fresh+5)) ::
        .branch false (labelAt (fresh+2)) :: .label (labelAt (fresh+4)) :: middle.items
      nodes := breakSymbolic ctx path exits ann fresh :: nextSymbolic ctx path exits prep condition ann body fresh :: middle.nodes} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  refine ⟨header, ?_, middle.items.reverse, ?_⟩
  · simp [outputEq]
  · simp [outputEq, List.reverse_cons, List.append_assoc]

#print axioms while_next_roots
end Validator.Lower.FragmentV1.S4Homes.R3.Control
