import S4Shape.Callee.Entry

-- @ref LLP 0002.003#118-s4-the-route — exact expression equality for unchanged bodies needs only declared buffer dependencies.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1
open V2.ScanValues (exprBuffers)

mutual
theorem eval_supported_congr (f : Frame) (s : State) (g : Frame) (t : State)
    (reads : ReadEqual f s g t) (e : Expr)
    (lengths : ∀ name ∈ exprBuffers e, eval f s (.len name) = eval g t (.len name)) :
    eval f s e = eval g t e := by
  cases e with
  | «local» name => exact reads name
  | lit value => rfl
  | len name => exact lengths name (by simp [exprBuffers])
  | unary op sign e | boolNot e | cast width sign e | inRange sign e lo hi =>
    have equal := eval_supported_congr f s g t reads e (by simpa only [exprBuffers] using lengths)
    simp only [eval,equal]
  | binary op sign a b | andThen a b | orElse a b | safe op sign a b lo hi =>
    have left := eval_supported_congr f s g t reads a (fun name member =>
      lengths name (by simp only [exprBuffers,List.mem_append]; exact Or.inl member))
    have right := eval_supported_congr f s g t reads b (fun name member =>
      lengths name (by simp only [exprBuffers,List.mem_append]; exact Or.inr member))
    simp only [eval,left,right]
  | lane op es =>
    have equal := evalList_supported_congr f s g t reads es (by simpa only [exprBuffers] using lengths)
    simp only [eval,equal]
theorem evalList_supported_congr (f : Frame) (s : State) (g : Frame) (t : State)
    (reads : ReadEqual f s g t) (es : List Expr)
    (lengths : ∀ name ∈ es.flatMap exprBuffers, eval f s (.len name) = eval g t (.len name)) :
    evalList f s es = evalList g t es := by
  cases es with
  | nil => rfl
  | cons e es =>
    have first := eval_supported_congr f s g t reads e (fun name member =>
      lengths name (by simp only [List.flatMap_cons,List.mem_append]; exact Or.inl member))
    have rest := evalList_supported_congr f s g t reads es (fun name member =>
      lengths name (by simp only [List.flatMap_cons,List.mem_append]; exact Or.inr member))
    simp only [evalList,first,rest]
end

#print axioms eval_supported_congr
#print axioms evalList_supported_congr
end S4Shape.Callee
