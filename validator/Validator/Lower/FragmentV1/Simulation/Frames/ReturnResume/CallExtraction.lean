import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.SubBuild
import Validator.Lower.FragmentV1.Simulation.Frames.Context

/-!
[inferred] Follow the suspended structural path through actual builder
sequencing, preserving its full continuation when choosing the call recipe.
-- @ref LLP 0002.003#34-producers — locate the specific suspended call in the independently checked lowering.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem statement_contains_call (ctx : Context) (stmt : Stmt) (path : List Nat)
    (tail : List ControlPoint) (exits : Exits) (source : ControlContext.Node)
    (member : source ∈ ControlContext.statement path tail stmt)
    (destinations : List Name) (name : Name) (args : List CallArg) (location : Site)
    (call : source.source = .statement (.call destinations name args location)) :
    SubBuild (Certificate.call ctx source.path (source.tail.headD .endFunction) destinations name args)
      (Certificate.statement ctx path exits (tail.headD .endFunction) stmt) := by
  induction stmt generalizing path tail exits with
  | seq first second firstIH secondIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with rfl | hfirst | hsecond
    · cases call
    · have child := firstIH _ _ exits hfirst
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child
        | (apply subBuild_left child; intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply subBuild_right; intro _)
    · have child := secondIH _ _ exits hsecond
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child
        | (apply subBuild_left child; intro _; exact tail_emit _)
        | (apply subBuild_right; intro _)
  | ite prep condition yes no prepIH yesIH noIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | ((hprep | rfl) | hyes) | hno
    · cases call
    · have child := prepIH _ _ exits hprep
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child
        | (apply subBuild_left child; intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply subBuild_right; intro _)
    · cases call
    · have child := yesIH _ _ exits hyes
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child
        | (apply subBuild_left child; intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply subBuild_right; intro _)
    · have child := noIH _ _ exits hno
      rw [Certificate.statement.eq_def]
      repeat' first
        | exact child
        | (apply subBuild_left child; intro _;
            repeat' first
              | exact tail_emit _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply subBuild_right; intro _)
  | «while» prep condition annotation body prepIH bodyIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append,
      List.not_mem_nil, or_false] at member
    rcases member with rfl | (((rfl | hprep) | rfl) | hbody) | (rfl | rfl)
    · cases call
    · cases call
    · rw [Certificate.statement.eq_def]
      apply subBuild_right; intro start
      apply subBuild_right; intro finish
      apply subBuild_right; intro _
      apply subBuild_right; intro _
      apply subBuild_right; intro head
      apply subBuild_right; intro test
      apply subBuild_right; intro next
      apply subBuild_right; intro broken
      apply subBuild_right; intro bodyLabel
      have child := prepIH (path++[1]) (.loopTest prep condition annotation body :: tail)
        {exits with broken := broken, continued := head} hprep
      repeat' first
        | exact child
        | (apply subBuild_left child; intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply subBuild_right; intro _)
    · cases call
    · rw [Certificate.statement.eq_def]
      apply subBuild_right; intro start
      apply subBuild_right; intro finish
      apply subBuild_right; intro _
      apply subBuild_right; intro _
      apply subBuild_right; intro head
      apply subBuild_right; intro test
      apply subBuild_right; intro next
      apply subBuild_right; intro broken
      apply subBuild_right; intro bodyLabel
      have child := bodyIH (path++[3]) (.loopNext prep condition annotation body :: tail)
        {exits with broken := broken, continued := head} hbody
      repeat' first
        | exact child
        | (apply subBuild_left child; intro _;
            repeat' first
              | exact tail_emit _
              | exact tail_addNode _ _ _ _ _ _
              | exact tail_expression _ _ _
              | exact tail_statement _ _ _ _ _
              | refine tail_bind _ _ ?_ (fun _ => ?_))
        | (apply subBuild_right; intro _)
    · cases call
    · cases call
  | call dst callee actuals site =>
    have same : source = ⟨path, .statement (.call dst callee actuals site), tail⟩ := by
      simpa only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] using member
    rw [same] at call ⊢
    cases call
    have child := subBuild_self (Certificate.call ctx path (tail.headD .endFunction) destinations name args)
      (tail_call _ _ _ _ _ _)
    rw [Certificate.statement.eq_def]
    repeat' first
      | exact child
      | (apply subBuild_left child; intro _; exact tail_emit _)
      | (apply subBuild_right; intro _)
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | ret | breakLoop | continueLoop =>
    all_goals
      simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
      subst source
      cases call

theorem function_contains_call (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (layout : FunctionFrame) (types : Frame)
    (found : requireSome (allocation.frames.find? (·.function == fn.name)) ("missing frame: " ++ fn.name) = .ok layout)
    (checked : fromIR (staticFrame p fn) = .ok types)
    (source : ControlContext.Node) (member : source ∈ ControlContext.function fn)
    (destinations : List Name) (name : Name) (args : List CallArg) (location : Site)
    (call : source.source = .statement (.call destinations name args location)) :
    let ctx := Context.mk p allocation fn layout types
      (layout.homes.foldl (fun map h => map.insert h.name h) {})
    SubBuild (Certificate.call ctx source.path (source.tail.headD .endFunction) destinations name args)
      (lowerFunction p allocation fn) := by
  dsimp only
  rcases List.mem_append.mp member with body | finish
  · have child := statement_contains_call
      (Context.mk p allocation fn layout types (layout.homes.foldl (fun map h => map.insert h.name h) {}))
      fn.body [] [] (Exits.mk (returnLabel fn.name) (returnLabel fn.name) (returnLabel fn.name))
      source body destinations name args location call
    unfold lowerFunction
    rw [found, checked]
    change SubBuild _ (do
      mark (functionLabel fn.name)
      if fn.name == p.entry.function then ingress _ else slot false 30 layout layout.savedLink
      constant 0 0
      for h in layout.homes do
        let parameter := fn.params.any fun param => match param with
          | .value name => name == h.name
          | .inout names => names.contains h.name
          | .buffer _ => false
        if !parameter then slot false 0 layout h.offset
      for param in fn.params do
        if let .value name := param then
          let h ← home layout name
          if let some reg := h.register then memoryAt true (← sizeOf h.ty) (homeRegister reg) 6 (layout.offset + h.offset)
      statement _ [] _ .endFunction fn.body
      mark (returnLabel fn.name)
      addNode _ [] .endFunction (returnLabel fn.name) (returnLabel fn.name) _
      if fn.name == p.entry.function then
        if layout.results.length > 3 then throw (.unsupported "entry has more than three results")
        for (offset, j) in layout.results.zipIdx do slot true (BitVec.ofNat 5 j) layout offset
        for j in [:10] do memoryAt true .x (BitVec.ofNat 5 (19+j)) 6 (8*j)
      slot true 30 layout layout.savedLink
      ins (.branchReg 30 true))
    repeat' first
      | exact child
      | (apply subBuild_left child; intro _;
          repeat' first
            | exact tail_pure _
            | exact tail_emit _
            | exact tail_addNode _ _ _ _ _ _
            | exact tail_slot _ _ _ _
            | exact tail_memoryAt _ _ _ _ _
            | exact tail_error _
            | refine tail_bind _ _ ?_ (fun _ => ?_)
            | apply tail_if
            | (apply tail_forIn; intro _ _)
            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
            | (dsimp only; split))
      | (apply subBuild_right; intro _)
      | (dsimp only; split)
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finish
    rw [same] at call
    cases call

#print axioms statement_contains_call
#print axioms function_contains_call
end Validator.Lower.FragmentV1.Simulation.Frames
