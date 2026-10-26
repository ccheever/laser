import S4Homes.Recipe.QRet.LoopPath
import S4Homes.Recipe.QRet.LoopLayout
import S4Homes.Recipe.QRet.LoopNodes

/-!
[observed] S3 structured-join paths execute only PC-changing instructions.
S4 control transport retains all relation fields, including suspended spills.
-- @ref LLP 0002.003#118-s4-the-route — execute configured joins after loop completion.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc RowSyntax
open Encode (Item Label)
open Simulation.Statements (relative_target source_root_mem)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def PointsMatch (source : ControlContext.Node) (tail : List ControlPoint) : Prop :=
  match source.source with
  | .endFunction => tail = []
  | point => tail = point :: source.tail

def Destination {image : Image} (stream : Stream image) (fn : Function)
    (tail : List ControlPoint) (label : Label) : Prop :=
  ∃ source ∈ ControlContext.function fn, ∃ symbolic ∈ stream.symbolic.nodes,
    nodeKey symbolic = (fn.name, source.path, source.source) ∧
      PointsMatch source tail ∧ Flow stream.symbolic.items label symbolic.startLabel

theorem Destination.prepend {image : Image} {stream : Stream image} {fn : Function}
    {tail : List ControlPoint} {first last : Label} (h : Destination stream fn tail last)
    (flow : Flow stream.symbolic.items first last) : Destination stream fn tail first := by
  obtain ⟨source, member, symbolic, included, key, matching, path⟩ := h
  exact ⟨source, member, symbolic, included, key, matching, flow.trans path⟩

def BreakClosed {image : Image} (stream : Stream image) (fn : Function)
    (source : ControlContext.Node) : Prop :=
  ∃ symbolic ∈ stream.symbolic.nodes,
    nodeKey symbolic = (fn.name, source.path, source.source) ∧
      Destination stream fn source.tail symbolic.startLabel

theorem statement_begin {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {stmt : Stmt} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation stmt).run {fresh} = .ok ((), output)) :
    ∃ after, output.items.reverse = .label (labelAt fresh) :: after := by
  obtain ⟨_, after, shape⟩ := statement_root h
  exact ⟨after, shape⟩

theorem flow_between {items left right : List Item} {first last : Label}
    (before after : List Item) (shape : items = before++left++right++after)
    (finish : ∃ prior, left = prior++[.label first])
    (start : ∃ rest, right = .label last::rest) : Flow items first last := by
  obtain ⟨prior, finish⟩ := finish
  obtain ⟨rest, start⟩ := start
  exact .adjacent (before++prior) (rest++after) first last (by simp [shape, finish, start, List.append_assoc])

theorem flow_finish_label {items left : List Item} {first last : Label}
    (before after : List Item) (shape : items = before++left++(.label last::after))
    (finish : ∃ prior, left = prior++[.label first]) : Flow items first last :=
  flow_between before after (by simpa only [List.append_assoc, List.singleton_append] using shape)
    finish ⟨[], rfl⟩

theorem flow_finish_jump {items left : List Item} {first last : Label}
    (before after : List Item) (shape : items = before++left++(.branch false last::after))
    (finish : ∃ prior, left = prior++[.label first]) (marked : Marked items last) : Flow items first last := by
  obtain ⟨prior, finish⟩ := finish
  exact .jump (before++prior) after first last (by simp [shape, finish, List.append_assoc]) marked

/-- The continuation hypothesis belongs only to the outer recipe boundary;
all child destinations and joins are derived from successful builder runs. -/
theorem statement_breaks {image : Image} (stream : Stream image) (fn : Function)
    (ctx : Context) (sameFn : ctx.fn = fn) (stmt : Stmt) :
    ∀ path tail exits continuation fresh output before after,
      (recipeStatement ctx path exits continuation stmt).run {fresh} = .ok ((), output) →
      stream.symbolic.items = before++output.items.reverse++after →
      (∀ node ∈ output.nodes, node ∈ stream.symbolic.nodes) →
      (∀ source ∈ ControlContext.statement path tail stmt, source ∈ ControlContext.function fn) →
      Destination stream fn tail (labelAt (fresh+1)) →
      ∀ source ∈ ControlContext.statement path tail stmt, ∀ ann,
        source.source = .loopBreak ann → BreakClosed stream fn source := by
  induction stmt with
  | seq first second ihFirst ihSecond =>
    intro path tail exits continuation fresh output before after run items included sources normal source member ann point
    obtain ⟨firstOut, secondFresh, secondOut, firstRun, secondRun, shape, firstNodes, secondNodes⟩ := seq_layout run
    have firstItems : stream.symbolic.items = (before++[.label (labelAt fresh)]) ++ firstOut.items.reverse ++
        (secondOut.items.reverse++[.label (labelAt (fresh+1))]++after) := by simp [items, shape, List.append_assoc]
    have secondItems : stream.symbolic.items = (before++[.label (labelAt fresh)]++firstOut.items.reverse) ++ secondOut.items.reverse ++
        ([.label (labelAt (fresh+1))]++after) := by simp [items, shape, List.append_assoc]
    have firstSources : ∀ next ∈ ControlContext.statement (path++[0]) (.statement second::tail) first,
        next ∈ ControlContext.function fn := by
      intro next hm; apply sources; simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
    have secondSources : ∀ next ∈ ControlContext.statement (path++[1]) tail second,
        next ∈ ControlContext.function fn := by
      intro next hm; apply sources; simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, or_true]
    have firstNormal : Destination stream fn (.statement second::tail) (labelAt (fresh+2+1)) := by
      refine ⟨⟨path++[1], .statement second, tail⟩, secondSources _ (source_root_mem _ _ _),
        rootSymbolic ctx (path++[1]) exits second secondFresh, included _ (secondNodes _ (statement_root secondRun).1), ?_, rfl, ?_⟩
      · simp [nodeKey, rootSymbolic, sameFn]
      · exact flow_between (before++[.label (labelAt fresh)]) ([.label (labelAt (fresh+1))]++after)
          (by simpa [items, shape, List.append_assoc] using firstItems) (statement_finish firstRun) (statement_begin secondRun)
    have secondNormal : Destination stream fn tail (labelAt (secondFresh+1)) := normal.prepend
      (flow_finish_label (before++[.label (labelAt fresh)]++firstOut.items.reverse) after
        (by simpa only [List.singleton_append] using secondItems) (statement_finish secondRun))
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with root | left | right
    · subst source; cases point
    · exact ihFirst _ _ _ _ _ _ _ _ firstRun firstItems (fun n m => included n (firstNodes n m)) firstSources firstNormal _ left ann point
    · exact ihSecond _ _ _ _ _ _ _ _ secondRun secondItems (fun n m => included n (secondNodes n m)) secondSources secondNormal _ right ann point
  | ite prep condition yes no ihPrep ihYes ihNo =>
    intro path tail exits continuation fresh output before after run items included sources normal source member ann point
    obtain ⟨prepOut, exprItems, yesFresh, yesOut, noFresh, noOut,
      prepRun, yesRun, noRun, shape, prepNodes, yesNodes, noNodes, testNode⟩ := ite_layout run
    let codeBefore := before++[.label (labelAt fresh)]
    let yesBefore := codeBefore++prepOut.items.reverse++[.label (labelAt (fresh+2))]++exprItems++[.compareBranch .x64 false 0 (labelAt (fresh+3))]
    let noBefore := yesBefore++yesOut.items.reverse++[.branch false (labelAt (fresh+4)), .label (labelAt (fresh+3))]
    have prepItems : stream.symbolic.items = codeBefore++prepOut.items.reverse++
        (.label (labelAt (fresh+2))::(exprItems++[.compareBranch .x64 false 0 (labelAt (fresh+3))]++yesOut.items.reverse++
          [.branch false (labelAt (fresh+4)), .label (labelAt (fresh+3))]++noOut.items.reverse++[.label (labelAt (fresh+4)), .label (labelAt (fresh+1))]++after)) := by
      simp [items, shape, codeBefore, List.append_assoc]
    have yesItems : stream.symbolic.items = yesBefore++yesOut.items.reverse++
        (.branch false (labelAt (fresh+4))::.label (labelAt (fresh+3))::(noOut.items.reverse++[.label (labelAt (fresh+4)), .label (labelAt (fresh+1))]++after)) := by
      simp [items, shape, yesBefore, codeBefore, List.append_assoc]
    have noItems : stream.symbolic.items = noBefore++noOut.items.reverse++
        (.label (labelAt (fresh+4))::.label (labelAt (fresh+1))::after) := by
      simp [items, shape, noBefore, yesBefore, codeBefore, List.append_assoc]
    have joinItems : stream.symbolic.items = (noBefore++noOut.items.reverse)++
        .label (labelAt (fresh+4))::.label (labelAt (fresh+1))::after := by simp only [noItems, List.append_assoc]
    have joinFlow : Flow stream.symbolic.items (labelAt (fresh+4)) (labelAt (fresh+1)) := .adjacent _ _ _ _ joinItems
    have marked : Marked stream.symbolic.items (labelAt (fresh+4)) := ⟨_, _, joinItems⟩
    have prepSources : ∀ next ∈ ControlContext.statement (path++[0]) (.branch condition yes no::tail) prep,
        next ∈ ControlContext.function fn := by
      intro next hm; apply sources; simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
    have yesSources : ∀ next ∈ ControlContext.statement (path++[2]) tail yes,
        next ∈ ControlContext.function fn := by
      intro next hm; apply sources; simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
    have noSources : ∀ next ∈ ControlContext.statement (path++[3]) tail no,
        next ∈ ControlContext.function fn := by
      intro next hm; apply sources; simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
    have prepNormal : Destination stream fn (.branch condition yes no::tail) (labelAt (fresh+5+1)) := by
      refine ⟨⟨path++[1], .branch condition yes no, tail⟩, sources _ (by simp [ControlContext.statement]),
        branchSymbolic ctx path exits condition yes no fresh, included _ testNode, ?_, rfl, ?_⟩
      · simp [nodeKey, branchSymbolic, sameFn]
      · exact flow_finish_label _ _ prepItems (statement_finish prepRun)
    have yesNormal : Destination stream fn tail (labelAt (yesFresh+1)) :=
      (normal.prepend joinFlow).prepend (flow_finish_jump _ _ yesItems (statement_finish yesRun) marked)
    have noNormal : Destination stream fn tail (labelAt (noFresh+1)) :=
      (normal.prepend joinFlow).prepend (flow_finish_label _ _ noItems (statement_finish noRun))
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | prepared | tested | chosenYes | chosenNo
    · subst source; cases point
    · exact ihPrep _ _ _ _ _ _ _ _ prepRun (by simpa only [List.singleton_append] using prepItems)
        (fun n m => included n (prepNodes n m)) prepSources prepNormal _ prepared ann point
    · subst source; cases point
    · exact ihYes _ _ _ _ _ _ _ _ yesRun (by simpa only [List.cons_append, List.nil_append, List.append_assoc] using yesItems)
        (fun n m => included n (yesNodes n m)) yesSources yesNormal _ chosenYes ann point
    · exact ihNo _ _ _ _ _ _ _ _ noRun (by simpa only [List.cons_append, List.nil_append, List.append_assoc] using noItems)
        (fun n m => included n (noNodes n m)) noSources noNormal _ chosenNo ann point
  | «while» prep condition annotation body ihPrep ihBody =>
    intro path tail exits continuation fresh output before after run items included sources normal source member ann point
    obtain ⟨prepOut, exprItems, bodyFresh, bodyOut, prepRun, bodyRun, shape,
      prepNodes, bodyNodes, testNode, nextNode, breakNode⟩ := while_layout run
    let codeBefore := before++[.label (labelAt fresh), .label (labelAt (fresh+2))]
    let bodyBefore := codeBefore++prepOut.items.reverse++[.label (labelAt (fresh+3))]++exprItems++
      [.compareBranch .x64 false 0 (labelAt (fresh+5)), .label (labelAt (fresh+6))]
    have prepItems : stream.symbolic.items = codeBefore++prepOut.items.reverse++
        (.label (labelAt (fresh+3))::(exprItems++[.compareBranch .x64 false 0 (labelAt (fresh+5)), .label (labelAt (fresh+6))]++
        bodyOut.items.reverse++[.label (labelAt (fresh+4)), .branch false (labelAt (fresh+2)), .label (labelAt (fresh+5)), .label (labelAt (fresh+1))]++after)) := by
      simp [items, shape, codeBefore, List.append_assoc]
    have bodyItems : stream.symbolic.items = bodyBefore++bodyOut.items.reverse++
        (.label (labelAt (fresh+4))::.branch false (labelAt (fresh+2))::.label (labelAt (fresh+5))::.label (labelAt (fresh+1))::after) := by
      simp [items, shape, bodyBefore, codeBefore, List.append_assoc]
    have breakItems : stream.symbolic.items = (bodyBefore++bodyOut.items.reverse++
        [.label (labelAt (fresh+4)), .branch false (labelAt (fresh+2))])++
        .label (labelAt (fresh+5))::.label (labelAt (fresh+1))::after := by
      simp [bodyItems, List.append_assoc]
    have breakFlow : Flow stream.symbolic.items (labelAt (fresh+5)) (labelAt (fresh+1)) := .adjacent _ _ _ _ breakItems
    have prepSources : ∀ next ∈ ControlContext.statement (path++[1]) (.loopTest prep condition annotation body::tail) prep,
        next ∈ ControlContext.function fn := by
      intro next hm; apply sources; simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
    have bodySources : ∀ next ∈ ControlContext.statement (path++[3]) (.loopNext prep condition annotation body::tail) body,
        next ∈ ControlContext.function fn := by
      intro next hm; apply sources; simp only [ControlContext.statement, List.mem_cons, List.mem_append, hm, true_or, or_true]
    have prepNormal : Destination stream fn (.loopTest prep condition annotation body::tail) (labelAt (fresh+7+1)) := by
      refine ⟨⟨path++[2], .loopTest prep condition annotation body, tail⟩, sources _ (by simp [ControlContext.statement]),
        testSymbolic ctx path exits prep condition annotation body fresh, included _ testNode, ?_, rfl, ?_⟩
      · simp [nodeKey, testSymbolic, sameFn]
      · exact flow_finish_label _ _ prepItems (statement_finish prepRun)
    have bodyNormal : Destination stream fn (.loopNext prep condition annotation body::tail) (labelAt (bodyFresh+1)) := by
      refine ⟨⟨path++[4], .loopNext prep condition annotation body, tail⟩, sources _ (by simp [ControlContext.statement]),
        nextSymbolic ctx path exits prep condition annotation body fresh, included _ nextNode, ?_, rfl, ?_⟩
      · simp [nodeKey, nextSymbolic, sameFn]
      · exact flow_finish_label _ _ bodyItems (statement_finish bodyRun)
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false, or_assoc] at member
    rcases member with root | header | prepared | tested | bodyNode | next | broken
    · subst source; cases point
    · subst source; cases point
    · exact ihPrep _ _ _ _ _ _ _ _ prepRun (by simpa only [List.singleton_append] using prepItems)
        (fun n m => included n (prepNodes n m)) prepSources prepNormal _ prepared ann point
    · subst source; cases point
    · exact ihBody _ _ _ _ _ _ _ _ bodyRun (by simpa only [List.cons_append, List.nil_append, List.append_assoc] using bodyItems)
        (fun n m => included n (bodyNodes n m)) bodySources bodyNormal _ bodyNode ann point
    · subst source; cases point
    · subst source
      exact ⟨breakSymbolic ctx path exits annotation fresh, included _ breakNode,
        by simp [nodeKey, breakSymbolic, sameFn], normal.prepend breakFlow⟩
  | skip | assign destination value | guard condition site code | fact fact
  | invariant clause | checkAccess buffer index fields write check
  | loadLane destination buffer offset check | storeLane buffer offset value check
  | load destination buffer index field check | store buffer index field value check
  | call destinations function args site | ret values | breakLoop | continueLoop =>
    all_goals intro path tail exits continuation fresh output before after run items included sources normal source member ann point
    all_goals simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
    all_goals subst source; cases point


#print axioms statement_breaks
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.LoopProof
