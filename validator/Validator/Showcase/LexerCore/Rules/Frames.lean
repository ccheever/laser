import Validator.Showcase.LexerCore.Rules.Locals

/-!
[inferred] Separate finite declaration metadata from the caller's fresh-cell
base. A concrete helper can certify its allocation once at zero, then shift
that certificate to every caller heap without repeating the root search.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — fresh abstract cells and coherent borrowed roots.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

def shiftBinding (base : Nat) (b : Binding) : Binding :=
  ⟨b.decl,base+b.cell,base+b.root⟩

def allocationStep (base : Nat) (bs : List Binding) (entry : Local × Nat) : List Binding :=
  let root := match bs.find? (fun b => b.decl.root == entry.1.root) with
    | some b => b.root
    | none => base+entry.2
  bs ++ [⟨entry.1,base+entry.2,root⟩]

def allocatedBindings (base : Nat) (locals : List Local) : List Binding :=
  locals.zipIdx.foldl (allocationStep base) []

 theorem allocation_step_shift (base : Nat) (bs : List Binding) (entry : Local × Nat) :
    allocationStep base (bs.map (shiftBinding base)) entry =
      (allocationStep 0 bs entry).map (shiftBinding base) := by
  simp only [allocationStep,List.find?_map,Function.comp_def,shiftBinding]
  cases found : bs.find? (fun b => b.decl.root == entry.1.root) <;>
    simp [found,shiftBinding,List.map_append]

 theorem allocated_bindings_shift (base : Nat) (locals : List Local) :
    allocatedBindings base locals = (allocatedBindings 0 locals).map (shiftBinding base) := by
  have fold : ∀ (entries : List (Local × Nat)) (bs : List Binding),
      entries.foldl (allocationStep base) (bs.map (shiftBinding base)) =
        (entries.foldl (allocationStep 0) bs).map (shiftBinding base) := by
    intro entries
    induction entries with
    | nil => intro bs; rfl
    | cons entry entries ih =>
      intro bs
      simp only [List.foldl_cons,allocation_step_shift]
      exact ih _
  exact fold locals.zipIdx []

 theorem allocate_frame_eq (fn : Function) (s : State)
    (unique : distinct (fn.locals.map (·.name)) = true)
    (localsValid : fn.locals.all (·.ty.valid) = true)
    (resultsValid : fn.results.all Ty.valid = true) :
    allocateFrame fn s = .ok
      (⟨fn.name,allocatedBindings s.nextCell fn.locals,[],fn.results⟩,
        { s with nextCell := s.nextCell+fn.locals.length }) := by
  simp only [allocateFrame,unique,localsValid,resultsValid,Bool.not_true,Bool.or_self,
    Bool.false_eq_true,↓reduceIte]
  rfl

 theorem allocate_frame_from_zero (fn : Function) (s : State)
    (unique : distinct (fn.locals.map (·.name)) = true)
    (localsValid : fn.locals.all (·.ty.valid) = true)
    (resultsValid : fn.results.all Ty.valid = true)
    (computed : allocatedBindings 0 fn.locals = bindings) :
    allocateFrame fn s = .ok
      (⟨fn.name,bindings.map (shiftBinding s.nextCell),[],fn.results⟩,
        { s with nextCell := s.nextCell+fn.locals.length }) := by
  rw [allocate_frame_eq fn s unique localsValid resultsValid,allocated_bindings_shift,computed]

#print axioms allocated_bindings_shift
#print axioms allocate_frame_from_zero
end Validator.Showcase.FragmentV1.Hoare.CoreRules
