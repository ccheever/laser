import S4Shape.V2.Prep.ScalarEntry

/-!
[inferred] Match borrowed scalar cells through parent names; root partition
agreement follows from ready-frame declarations, independently of cell ids.
-- @ref LLP 0002.003#118-s4-the-route — recover the two independent borrowed-entry components after the shared repair.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false

theorem binding_cell_eq_iff (distinct : Hoare.CellDistinct frame)
    (first : frame.binding x = .ok b) (second : frame.binding y = .ok e) :
    (b.cell = e.cell ↔ x = y) := by
  constructor
  · intro same
    have bindings := cell_injective distinct (binding_member first) (binding_member second) same
    exact (binding_name first).symm.trans
      ((congrArg (fun b : Binding => b.decl.name) bindings).trans (binding_name second))
  · intro same
    subst y
    exact congrArg Binding.cell (Except.ok.inj (first.symm.trans second))

theorem alias_equal_of_ready (readyF : FrameReady fn c) (readyV : FrameReady vn d)
    (roots : ∀ name ∈ inoutNames fn, ∀ b e,
      c.frame.binding name = .ok b → d.frame.binding name = .ok e → b.decl.root = e.decl.root) :
    AliasEqual fn c d := by
  intro names formal x memberX y memberY b e b' e' bx by_ vx vy
  have nx : x ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout names,formal,memberX⟩
  have ny : y ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout names,formal,memberY⟩
  refine ⟨(binding_cell_eq_iff readyF.2.2.2.1 bx by_).trans
    (binding_cell_eq_iff readyV.2.2.2.1 vx vy).symm,?_⟩
  have rootF := readyF.2.2.2.2.2.1 b (binding_member bx) e (binding_member by_)
  have rootV := readyV.2.2.2.2.2.1 b' (binding_member vx) e' (binding_member vy)
  rw [rootF,rootV,roots x nx b b' bx vx,roots y ny e e' by_ vy]

theorem alias_equal_same_ready (readyF : FrameReady fn c) (readyV : FrameReady fn d) : AliasEqual fn c d := by
  apply alias_equal_of_ready readyF readyV
  intro name _ b e source target
  have shape := readyF.2.2.1.trans readyV.2.2.1.symm
  have decl : b.decl = e.decl := by
    simpa only [source,target,Except.map,Except.ok.injEq] using binding_declarations_equal shape name
  exact congrArg Local.root decl

theorem mapped_borrowed_field {baseF baseV : Config} {bf ev : Binding} (map : SuspendedCellMap c d)
    (source : c.frame.binding parentName = .ok b) (target : d.frame.binding parentName = .ok e)
    (enteredF : baseF.frame.binding formalName = .ok bf) (enteredV : baseV.frame.binding formalName = .ok ev)
    (cellF : bf.cell = b.cell) (cellV : ev.cell = e.cell) :
    ∃ bf ev, baseF.frame.binding formalName = .ok bf ∧ baseV.frame.binding formalName = .ok ev ∧
      map.owns bf.cell ∧ map.rename bf.cell = ev.cell := by
  refine ⟨bf,ev,enteredF,enteredV,?_,?_⟩
  · rw [cellF]
    exact map.current b (binding_member source)
  · rw [cellF,cellV]
    exact map.named parentName b e source target

#print axioms alias_equal_same_ready
#print axioms mapped_borrowed_field
end S4Shape.Callee
