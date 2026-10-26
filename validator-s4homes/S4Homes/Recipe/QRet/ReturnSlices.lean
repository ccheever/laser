import S4Homes.Recipe.QRet.ReturnEvaluate
import S4Homes.Recipe.QRet.ReturnTraceFunctions
import S4Homes.Recipe.QRet.RowWindow

/-!
[observed] S3 return-loop slice induction, with local recipeExpression resolvers
constructed from configured syntax rather than a legacy certificate.
-- @ref LLP 0002.003#118-s4-the-route — extract every configured return recipeExpression and result store.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc RowSyntax _root_.Validator.Lower.FragmentV1.Recipe
open Encode (Item Label)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 1000000

def returnLoop (ctx : Context) (pairs : List (Expr × Nat)) : Build Unit := do
  for (expr, offset) in pairs do
    recipeExpression ctx 0 expr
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
    returnLoop ctx ((expr, offset) :: rest) = (do recipeExpression ctx 0 expr; slot false 0 ctx.frame offset; returnLoop ctx rest) := by
  simp only [returnLoop, List.forIn_cons, bind_assoc, pure_bind]

theorem loop_slices (image : Image) (ctx : Context) (code all : Labels)
    (es : List Expr) (offsets : List Nat) (arity : es.length = offsets.length)
    (start finish : Nat) (codeWF : code.WF)
    (names : image.poolOffsets.map (·.name) = ctx.program.constants.map (·.name))
    (slice : ActionSliceAt image code all (returnLoop ctx (es.zip offsets)) start finish) :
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
        (recipeExpression ctx 0 expr) (do slot false 0 ctx.frame offset; returnLoop ctx (rest.zip offsets)) start finish
        (framed_of_tail (tail_bind _ _ (tail_slot _ _ _ _) (fun _ => tail_returnLoop _ _))) slice
      obtain ⟨afterStore, storeSlice, tailSlice⟩ := ActionSliceAt.sequence image code all
        (slot false 0 ctx.frame offset) (returnLoop ctx (rest.zip offsets)) middle finish
        (framed_of_tail (tail_returnLoop _ _)) storeTail
      have storeInfo := ActionSlice.code image (slot false 0 ctx.frame offset) middle afterStore
        (compactMemoryAt false .x 0 6 (ctx.frame.offset + offset)) (action_memoryAt false .x 0 6 (ctx.frame.offset + offset))
        (ActionSliceAt.forget image code all _ _ _ storeSlice)
      rw [storeInfo.1] at tailSlice
      refine .cons expr offset rest offsets start middle finish
        (ActionSliceAt.recipeExpression image ctx 0 expr code all start middle codeWF names exprSlice) ?_ (ih offsets same _ tailSlice)
      intro j hj
      have elem := congrArg (fun xs : List Arm64.Instr => xs[j]?) storeInfo.2.2.2
      simpa only [List.getElem?_take, if_pos hj, List.getElem?_drop] using elem


#print axioms loop_slices
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
