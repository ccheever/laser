import Validator.Showcase.LexerCore.Rules.Frames

/-!
[inferred] Cell and root metadata of a zero-based frame. Root identities name
the first declaration with that root; no assumption of distinct root names is
made, so record bundles are supported by the same lemmas.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — coherent root identities and distinct local cells.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

def indexedBindings (locals : List Local) : List Binding :=
  locals.zipIdx.map fun (decl,index) => ⟨decl,index,(locals.map (·.root)).idxOf decl.root⟩

 theorem indexed_declarations (locals : List Local) :
    (indexedBindings locals).map (·.decl) = locals := by
  simp only [indexedBindings,List.map_map]
  exact List.zipIdx_map_fst 0 locals

 theorem indexed_cells (locals : List Local) :
    (indexedBindings locals).map (·.cell) = List.range locals.length := by
  simp only [indexedBindings,List.map_map]
  exact (List.zipIdx_map_snd 0 locals).trans List.range_eq_range'.symm

 theorem indexed_distinct (locals : List Local) (base : Nat) :
    (((indexedBindings locals).map (shiftBinding base)).map (·.cell)).Pairwise (· ≠ ·) := by
  have cells : (((indexedBindings locals).map (shiftBinding base)).map (·.cell)) =
      ((indexedBindings locals).map (·.cell)).map (base+·) := by
    simp only [List.map_map,Function.comp_def,shiftBinding]
  rw [cells,indexed_cells]
  exact List.Pairwise.map (base+·) (fun x y different same => different (Nat.add_left_cancel same)) List.nodup_range

 theorem indexed_bounds (locals : List Local) (b : Binding) (member : b ∈ indexedBindings locals) :
    b.cell < locals.length ∧ b.root < locals.length := by
  obtain ⟨⟨decl,index⟩,inZip,eq⟩ := List.mem_map.mp member
  cases eq
  have indexBound : index < locals.length := by simpa using List.snd_lt_of_mem_zipIdx inZip
  have declMember : decl ∈ locals := List.fst_mem_of_mem_zipIdx inZip
  have rootMember : decl.root ∈ locals.map (·.root) := List.mem_map.mpr ⟨decl,declMember,rfl⟩
  have rootBound := List.idxOf_lt_length_of_mem rootMember
  exact ⟨indexBound,by simpa using rootBound⟩

 theorem idxOf_injective_on_members (xs : List Name) (a b : Name) (ha : a ∈ xs) (hb : b ∈ xs)
    (same : xs.idxOf a = xs.idxOf b) : a = b := by
  have ba := List.idxOf_lt_length_of_mem ha
  have bb := List.idxOf_lt_length_of_mem hb
  calc
    a = xs[xs.idxOf a] := (List.getElem_idxOf ba).symm
    _ = xs[xs.idxOf b] := by congr 1
    _ = b := List.getElem_idxOf bb

 theorem indexed_roots (locals : List Local) (b d : Binding)
    (hb : b ∈ indexedBindings locals) (hd : d ∈ indexedBindings locals) :
    b.root = d.root ↔ b.decl.root = d.decl.root := by
  obtain ⟨⟨left,i⟩,hl,rfl⟩ := List.mem_map.mp hb
  obtain ⟨⟨right,j⟩,hr,rfl⟩ := List.mem_map.mp hd
  constructor
  · intro same
    exact idxOf_injective_on_members (locals.map (·.root)) left.root right.root
      (List.mem_map.mpr ⟨left,List.fst_mem_of_mem_zipIdx hl,rfl⟩)
      (List.mem_map.mpr ⟨right,List.fst_mem_of_mem_zipIdx hr,rfl⟩) same
  · intro same
    dsimp at same ⊢
    rw [same]

 theorem shifted_declarations (locals : List Local) (base : Nat) :
    ((indexedBindings locals).map (shiftBinding base)).map (·.decl) = locals := by
  simpa only [List.map_map,Function.comp_def,shiftBinding] using indexed_declarations locals

 theorem shifted_bounds (locals : List Local) (base : Nat) (b : Binding)
    (member : b ∈ (indexedBindings locals).map (shiftBinding base)) :
    b.cell < base+locals.length ∧ b.root < base+locals.length ∧ base ≤ b.cell := by
  obtain ⟨original,inLayout,eq⟩ := List.mem_map.mp member
  cases eq
  have bound := indexed_bounds locals original inLayout
  dsimp [shiftBinding]
  omega

 theorem shifted_roots (locals : List Local) (base : Nat) (b d : Binding)
    (hb : b ∈ (indexedBindings locals).map (shiftBinding base))
    (hd : d ∈ (indexedBindings locals).map (shiftBinding base)) :
    b.root = d.root ↔ b.decl.root = d.decl.root := by
  obtain ⟨originalB,inB,eqB⟩ := List.mem_map.mp hb
  obtain ⟨originalD,inD,eqD⟩ := List.mem_map.mp hd
  cases eqB
  cases eqD
  simpa only [shiftBinding,Nat.add_left_cancel_iff] using indexed_roots locals originalB originalD inB inD

#print axioms indexed_distinct
#print axioms shifted_bounds
#print axioms shifted_roots
end Validator.Showcase.FragmentV1.Hoare.CoreRules
