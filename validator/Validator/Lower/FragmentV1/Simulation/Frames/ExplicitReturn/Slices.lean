import Validator.Lower.FragmentV1.Simulation.Frames.ExplicitReturn.TraceFunctions
import Validator.Lower.FragmentV1.Simulation.Frames.ExplicitReturn.Evaluate
import Validator.Lower.FragmentV1.Simulation.Expressions.ControlSlices

/-!
[inferred] Split real resolved return streams while retaining their shared
label resolver, exact offsets and complete expression/result arity.
-- @ref LLP 0002.003#34-producers — extract each expression and full result store from certified syntax.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.Explicit
open Showcase.FragmentV1 Certificate Recipe
open Simulation.Expressions
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 1000000

theorem framed_of_tail {action : Build α} (h : Tail action) : Framed action := by
  intro initial
  have eq : appendTail {fresh := initial.fresh} initial = initial := by cases initial; rfl
  have frame := h {fresh := initial.fresh} initial
  rw [eq] at frame
  exact frame

/-- Extract a contiguous builder output from the full label/instruction pass. -/
theorem action_slice (image : Image) (items before suffix : List Item) (code all : Labels) (bytes : Nat)
    (gathered : gatherLabels (before ++ items ++ suffix) 0 {} = .ok (code, bytes))
    (pools : withPools code image.poolOffsets = .ok all)
    (resolved : resolveItems code all (before ++ items ++ suffix) 0 = .ok image.intentions)
    (extent : image.codeWords = image.intentions.length)
    (action : Build Unit) (fresh : Nat) (output : BuildState)
    (run : action.run {fresh} = .ok ((), output)) (outputItems : output.items.reverse = items) :
    ∃ finish, ActionSliceAt image code all action (itemBytes before) finish := by
  rw [List.append_assoc, gatherLabels_append] at gathered
  cases gb : gatherLabels before 0 {} with
  | error e => simp [gb, bind, Except.bind] at gathered
  | ok pair =>
    rcases pair with ⟨initial, start⟩
    have startEq : start = itemBytes before := by simpa using gatherLabels_bytes before 0 {} initial start gb
    subst start
    have wf := gatherLabels_wf before 0 {} initial (itemBytes before) .empty gb
    have restGather : gatherLabels (items ++ suffix) (itemBytes before) initial = .ok (code, bytes) := by
      simpa only [gb, bind, Except.bind] using gathered
    rw [gatherLabels_append] at restGather
    cases gi : gatherLabels items (itemBytes before) initial with
    | error e => simp [gi, bind, Except.bind] at restGather
    | ok pair =>
      rcases pair with ⟨final, finish⟩
      have gs : gatherLabels suffix finish final = .ok (code, bytes) := by
        simpa only [gi, bind, Except.bind] using restGather
      have finalWF := gatherLabels_wf items _ initial final finish wf gi
      have submap : Submap final code := (gather_preserves suffix finish final code bytes finalWF gs).2
      rw [List.append_assoc, resolveItems_append] at resolved
      cases rb : resolveItems code all before 0 with
      | error e => simp [rb, bind, Except.bind] at resolved
      | ok beforeCode =>
        have beforeBytes := resolveItems_length before 0 code all beforeCode rb
        have restResolve : (do let rest ← resolveItems code all (items ++ suffix) (itemBytes before)
                               pure (beforeCode ++ rest)) = .ok image.intentions := by
          simpa only [rb, bind, Except.bind, Nat.zero_add] using resolved
        rw [resolveItems_append] at restResolve
        cases ri : resolveItems code all items (itemBytes before) with
        | error e => simp [ri, bind, Except.bind] at restResolve
        | ok instructions =>
          cases rs : resolveItems code all suffix (itemBytes before + itemBytes items) with
          | error e => simp [ri, rs, bind, Except.bind] at restResolve
          | ok suffixCode =>
            have whole : image.intentions = beforeCode ++ instructions ++ suffixCode := by
              simpa [ri, rs, bind, Except.bind, pure, Except.pure, List.append_assoc] using restResolve.symm
            refine ⟨finish, fresh, output, instructions, run, ?_, pools, ?_, ?_, ?_, ?_⟩
            · exact ⟨initial, final, wf, by simpa only [outputItems] using gi, submap⟩
            · simpa only [outputItems] using ri
            · omega
            · rw [extent, whole, List.length_append, List.length_append]; omega
            · rw [whole, ← beforeBytes]
              simp

def returnLoop (ctx : Context) (pairs : List (Expr × Nat)) : Build Unit := do
  for (expr, offset) in pairs do
    expression ctx 0 expr
    slot false 0 ctx.frame offset

theorem tail_returnLoop (ctx : Context) (pairs : List (Expr × Nat)) : Tail (returnLoop ctx pairs) := by
  unfold returnLoop
  refine tail_bind _ _ ?_ (fun _ => tail_pure _)
  apply tail_forIn
  intro pair acc
  exact tail_bind _ _ (tail_expression _ _ _) (fun _ =>
    tail_bind _ _ (tail_slot _ _ _ _) (fun _ => tail_pure _))

theorem loop_nil (ctx : Context) : returnLoop ctx [] = pure () := rfl

theorem loop_cons (ctx : Context) (expr : Expr) (offset : Nat) (rest : List (Expr × Nat)) :
    returnLoop ctx ((expr, offset) :: rest) = (do expression ctx 0 expr; slot false 0 ctx.frame offset; returnLoop ctx rest) := by
  simp only [returnLoop, List.forIn_cons, bind_assoc, pure_bind]

theorem loop_slices (image : Image) (ctx : Context) (code all : Labels)
    (es : List Expr) (offsets : List Nat) (arity : es.length = offsets.length)
    (start finish : Nat) (slice : ActionSliceAt image code all (returnLoop ctx (es.zip offsets)) start finish) :
    ReturnSlices image ctx es offsets start finish := by
  induction es generalizing offsets start with
  | nil =>
    have empty : offsets = [] := List.eq_nil_of_length_eq_zero arity.symm
    subst offsets
    have h := ActionSlice.code image (returnLoop ctx []) start finish []
      (by intro initial; rfl) (ActionSliceAt.forget image code all _ _ _ slice)
    have eq : finish = start := by simpa using h.1
    subst finish
    exact .nil start
  | cons expr rest ih =>
    cases offsets with
    | nil => simp at arity
    | cons offset offsets =>
      have same : rest.length = offsets.length := by simpa using arity
      simp only [List.zip_cons_cons, loop_cons] at slice
      obtain ⟨middle, exprSlice, storeTail⟩ := ActionSliceAt.sequence image code all
        (expression ctx 0 expr) (do slot false 0 ctx.frame offset; returnLoop ctx (rest.zip offsets)) start finish
        (framed_of_tail (tail_bind _ _ (tail_slot _ _ _ _) (fun _ => tail_returnLoop _ _))) slice
      obtain ⟨afterStore, storeSlice, tailSlice⟩ := ActionSliceAt.sequence image code all
        (slot false 0 ctx.frame offset) (returnLoop ctx (rest.zip offsets)) middle finish
        (framed_of_tail (tail_returnLoop _ _)) storeTail
      have storeInfo := ActionSlice.code image (slot false 0 ctx.frame offset) middle afterStore
        (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset)) (action_memoryAt false .x 0 6 (ctx.frame.offset + offset))
        (ActionSliceAt.forget image code all _ _ _ storeSlice)
      rw [storeInfo.1] at tailSlice
      refine .cons expr offset rest offsets start middle finish
        (ActionSliceAt.forget image code all _ _ _ exprSlice) ?_ (ih offsets same _ tailSlice)
      intro j hj
      have elem := congrArg (fun xs : List Arm64.Instr => xs[j]?) storeInfo.2.2.2
      simpa only [List.getElem?_take, if_pos hj, List.getElem?_drop] using elem

#print axioms action_slice
#print axioms loop_slices
end Validator.Lower.FragmentV1.Simulation.Frames.Explicit
