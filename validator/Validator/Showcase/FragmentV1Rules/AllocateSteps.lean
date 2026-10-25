import Validator.Showcase.FragmentV1Rules.Locals

/-!
[inferred] Named steps avoid repeated normalization of the growing allocation fold.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — fresh local-frame allocation.
-/
namespace Validator.Showcase.FragmentV1.Hoare

def allocBindingStep (k : Nat) (bs : List Binding) (di : Local × Nat) : List Binding :=
  let root := match bs.find? (fun b => b.decl.root == di.1.root) with
    | some b => b.root
    | none => k + di.2
  bs ++ [⟨di.1,k+di.2,root⟩]

theorem allocateFrame_checked (fn : Function) (s : State)
    (names : distinct (fn.locals.map (·.name)) = true)
    (locals : fn.locals.all (·.ty.valid) = true) (results : fn.results.all Ty.valid = true) :
    allocateFrame fn s = .ok
      (⟨fn.name,fn.locals.zipIdx.foldl (allocBindingStep s.nextCell) [],[],fn.results⟩,
        {s with nextCell := s.nextCell+fn.locals.length}) := by
  simp only [allocateFrame,names,locals,results,Bool.not_true,Bool.or_self,Bool.false_eq_true,↓reduceIte]
  rfl

end Validator.Showcase.FragmentV1.Hoare
