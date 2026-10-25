import Validator.Showcase.LexerCore.LiveFrame

/-!
[inferred] A complete inout bundle is determined by declaration order and root
coherence. This applies to arbitrary frames, including already borrowed roots.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — inout borrows one complete coherent root.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
variable {f : Frame} {first : Binding} {locals : List Local}

 theorem root_member_names (shape : f.bindings.map (·.decl) = locals)
    (roots : ∀ b ∈ f.bindings, ∀ d ∈ f.bindings, b.root = d.root ↔ b.decl.root = d.decl.root)
    (member : first ∈ f.bindings) :
    (f.bindings.filter (·.root == first.root)).map (·.decl.name) =
      (locals.filter (·.root == first.decl.root)).map (·.name) := by
  have helper : ∀ xs : List Binding, (∀ b ∈ xs, b ∈ f.bindings) →
      (xs.filter (·.root == first.root)).map (·.decl) =
      (xs.map (·.decl)).filter (·.root == first.decl.root) := by
    intro xs
    induction xs with
    | nil => intro _; rfl
    | cons b xs ih =>
      intro subset
      have coherent := roots b (subset b (by simp)) first member
      have test : (b.root == first.root) = (b.decl.root == first.decl.root) := by
        simp only [beq_iff_eq] at *
        exact Bool.eq_iff_iff.mpr (by simpa only [beq_iff_eq] using coherent)
      simp only [List.filter_cons,List.map_cons,test]
      split <;> simp_all [ih (fun d hd => subset d (by simp [hd]))]
  have eq := helper f.bindings (fun _ h => h)
  have mapped := congrArg (List.map (·.name)) eq
  simpa only [shape,List.map_map,Function.comp_def] using mapped

 theorem root_bindings_ok (f : Frame) (names : List Name) (bindings : List Binding)
    (nonempty : names.isEmpty = false) (unique : distinct names = true)
    (lookups : names.mapM f.binding = .ok bindings) (head : bindings.head? = some first)
    (complete : (f.bindings.filter (·.root == first.root)).map (·.decl.name) = names) :
    rootBindings f names = .ok bindings := by
  simp [rootBindings,nonempty,unique,lookups,head,complete,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms root_member_names
#print axioms root_bindings_ok
end Validator.Showcase.FragmentV1.Lexer
