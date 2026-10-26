import S4Shape.Callee.PrepCallerBounds
import Validator.Showcase.LexerCore.LiveFrame

/-!
[inferred] Extend the entry's public scalar map to the whole current caller
frame before suspending it. Root partitions remain independent of this map.
-- @ref LLP 0002.003#118-s4-the-route — construct nested scalar ownership from the actual synchronized parent frames.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

structure SuspendedCellMap (c d : Config) where
  owns : Nat → Prop
  rename : Nat → Nat
  injective : ∀ x y, owns x → owns y → rename x = rename y → x = y
  current : ∀ b ∈ c.frame.bindings, owns b.cell
  callers : ∀ caller ∈ c.callers, ∀ b ∈ caller.frame.bindings, owns b.cell
  named : ∀ name b e, c.frame.binding name = .ok b → d.frame.binding name = .ok e →
    rename b.cell = e.cell
  bounds : ∀ cell, owns cell → cell < c.state.nextCell ∧ rename cell < d.state.nextCell
  values : ∀ cell, owns cell → c.state.cells cell = d.state.cells (rename cell)
  publicOnly : ∀ cell, owns cell →
    (∃ b ∈ c.frame.bindings, b.cell = cell) ∨
    (∃ caller ∈ c.callers, ∃ b ∈ caller.frame.bindings, b.cell = cell)

def NamedCellPair (c d : Config) (x y : Nat) : Prop :=
  ∃ name b e, c.frame.binding name = .ok b ∧ d.frame.binding name = .ok e ∧
    b.cell = x ∧ e.cell = y

theorem sync_live_frames {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d) :
    LiveFrame fn c ∧ LiveFrame fn d := by
  exact ⟨i.entries.frozenReady.live.after paired.frozenEffect.1 paired.frozenEffect.2.1
      paired.frozenEffect.2.2.1 paired.frozenEffect.2.2.2.1,
    i.entries.variantReady.live.after paired.variantEffect.1 paired.variantEffect.2.1
      paired.variantEffect.2.2.1 paired.variantEffect.2.2.2.1⟩

theorem sync_binding_exists {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d)
    (source : c.frame.binding name = .ok b) : ∃ e, d.frame.binding name = .ok e := by
  have shape : c.frame.bindings.map (·.decl) = d.frame.bindings.map (·.decl) := by
    rw [paired.frozenEffect.1,paired.variantEffect.1]
    exact i.entries.frozenReady.2.2.1.trans i.entries.variantReady.2.2.1.symm
  have same := binding_declarations_equal shape name
  cases target : d.frame.binding name with
  | error message => simp only [source,target,Except.map] at same; contradiction
  | ok e => exact ⟨e,rfl⟩

private theorem named_cell_pair_functional (distinct : Hoare.CellDistinct c.frame)
    (first : NamedCellPair c d x y) (second : NamedCellPair c d x z) : y = z := by
  obtain ⟨name,b,e,source,target,rfl,rfl⟩ := first
  obtain ⟨other,b',e',source',target',same,rfl⟩ := second
  have bindings := cell_injective distinct (binding_member source) (binding_member source') same.symm
  have names : name = other := (binding_name source).symm.trans
    ((congrArg (fun b : Binding => b.decl.name) bindings).trans (binding_name source'))
  subst other
  exact congrArg Binding.cell (Except.ok.inj (target.symm.trans target'))

private theorem named_cell_pair_injective (distinct : Hoare.CellDistinct d.frame)
    (first : NamedCellPair c d x z) (second : NamedCellPair c d y z) : x = y := by
  obtain ⟨name,b,e,source,target,rfl,rfl⟩ := first
  obtain ⟨other,b',e',source',target',rfl,same⟩ := second
  have bindings := cell_injective distinct (binding_member target) (binding_member target') same.symm
  have names : name = other := (binding_name target).symm.trans
    ((congrArg (fun b : Binding => b.decl.name) bindings).trans (binding_name target'))
  subst other
  exact congrArg Binding.cell (Except.ok.inj (source.symm.trans source'))

private theorem inherited_named_cell {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d)
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e)
    (owned : i.entries.cells.owns b.cell) : i.entries.cells.rename b.cell = e.cell := by
  rw [paired.frozenEffect.1] at source
  rw [paired.variantEffect.1] at target
  have formal : name ∈ inoutNames fn := by
    simpa only [binding_name source] using
      i.entries.cells.frozenSeparation b (binding_member source) owned
  obtain ⟨b',e',source',target',_,mapped⟩ := mapped_binding i.entries formal
  have sameF : b' = b := Except.ok.inj (source'.symm.trans source)
  have sameV : e' = e := Except.ok.inj (target'.symm.trans target)
  subst b'; subst e'
  exact mapped

private theorem inherited_named_cell_hit {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d)
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e)
    (owned : i.entries.cells.owns cell) (hit : i.entries.cells.rename cell = e.cell) : cell = b.cell := by
  rw [paired.frozenEffect.1] at source
  rw [paired.variantEffect.1] at target
  have formal : name ∈ inoutNames fn := by
    simpa only [binding_name target] using
      i.entries.cells.variantSeparation e (binding_member target) cell owned hit
  obtain ⟨b',e',source',target',own,mapped⟩ := mapped_binding i.entries formal
  have sameF : b' = b := Except.ok.inj (source'.symm.trans source)
  have sameV : e' = e := Except.ok.inj (target'.symm.trans target)
  subst b'; subst e'
  exact i.entries.cells.injective cell b.cell owned own (hit.trans mapped.symm)

private theorem named_pair_cells (paired : ReadEqual c.frame c.state d.frame d.state)
    (edge : NamedCellPair c d x y) : c.state.cells x = d.state.cells y := by
  obtain ⟨name,b,e,source,target,rfl,rfl⟩ := edge
  have reads := paired name
  simp only [Frame.read,source,target,Bind.bind,Except.bind] at reads
  cases first : c.state.cells b.cell <;> cases second : d.state.cells e.cell <;>
    simp_all [Option.toExcept]

noncomputable def suspended_cell_map_of_sync {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d) : SuspendedCellMap c d := by
  classical
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  let G : Nat → Nat → Prop := fun x y =>
    (i.entries.cells.owns x ∧ i.entries.cells.rename x = y) ∨ NamedCellPair c d x y
  have functional : ∀ {x y z}, G x y → G x z → y = z := by
    intro x y z first second
    rcases first with ⟨owned,mapped⟩ | first <;> rcases second with ⟨owned',mapped'⟩ | second
    · exact mapped.symm.trans mapped'
    · obtain ⟨name,b,e,source,target,rfl,rfl⟩ := second
      exact mapped.symm.trans (inherited_named_cell i paired source target owned)
    · obtain ⟨name,b,e,source,target,rfl,rfl⟩ := first
      exact (inherited_named_cell i paired source target owned').symm.trans mapped'
    · exact named_cell_pair_functional liveF.distinct first second
  have injective : ∀ {x y z}, G x z → G y z → x = y := by
    intro x y z first second
    rcases first with ⟨owned,mapped⟩ | first <;> rcases second with ⟨owned',mapped'⟩ | second
    · exact i.entries.cells.injective _ _ owned owned' (mapped.trans mapped'.symm)
    · obtain ⟨name,b,e,source,target,rfl,rfl⟩ := second
      exact inherited_named_cell_hit i paired source target owned mapped
    · obtain ⟨name,b,e,source,target,rfl,rfl⟩ := first
      exact (inherited_named_cell_hit i paired source target owned' mapped').symm
    · exact named_cell_pair_injective liveV.distinct first second
  let owns : Nat → Prop := fun x => ∃ y, G x y
  let rename : Nat → Nat := fun x => if h : owns x then Classical.choose h else 0
  have selected : ∀ x, ∀ h : owns x, G x (rename x) := by
    intro x h
    simpa only [rename,dif_pos h] using Classical.choose_spec h
  have current : ∀ b ∈ c.frame.bindings, owns b.cell := by
    intro b member
    have source : c.frame.binding b.decl.name = .ok b := by
      rw [paired.frozenEffect.1] at member ⊢
      exact i.entries.frozenBindings b member
    obtain ⟨e,target⟩ := sync_binding_exists i paired source
    exact ⟨e.cell,Or.inr ⟨_,b,e,source,target,rfl,rfl⟩⟩
  have oldValues := caller_cells_equal i.entries paired.frozenEffect paired.variantEffect
    (fun name _ => paired.reads name)
  have boundsValues : ∀ x y, G x y → x < c.state.nextCell ∧ y < d.state.nextCell ∧
      c.state.cells x = d.state.cells y := by
    intro x y edge
    rcases edge with ⟨owned,rfl⟩ | edge
    · have bounds := i.entries.cells.bounds x owned
      exact ⟨Nat.lt_of_lt_of_le bounds.1 paired.frozenEffect.2.2.1,
        Nat.lt_of_lt_of_le bounds.2 paired.variantEffect.2.2.1,oldValues x owned⟩
    · obtain ⟨name,b,e,source,target,rfl,rfl⟩ := edge
      exact ⟨(liveF.bounds b (binding_member source)).1,
        (liveV.bounds e (binding_member target)).1,
        named_pair_cells paired.reads ⟨name,b,e,source,target,rfl,rfl⟩⟩
  refine ⟨owns,rename,?_,current,?_,?_,?_,?_,?_⟩
  · intro x y ownX ownY same
    apply injective (selected x ownX)
    simpa only [same] using selected y ownY
  · intro caller member b owned
    rw [paired.frozenEffect.2.1] at member
    exact ⟨i.entries.cells.rename b.cell,Or.inl ⟨i.entries.cells.callers caller member b owned,rfl⟩⟩
  · intro name b e source target
    exact functional (selected b.cell (current b (binding_member source)))
      (Or.inr ⟨name,b,e,source,target,rfl,rfl⟩)
  · intro cell owned
    have facts := boundsValues _ _ (selected cell owned)
    exact ⟨facts.1,facts.2.1⟩
  · intro cell owned
    exact (boundsValues _ _ (selected cell owned)).2.2
  · intro cell owned
    rcases selected cell owned with ⟨old,_⟩ | ⟨name,b,e,source,_,same,_⟩
    · rcases i.entries.cells.publicOnly cell old with older | ⟨name,_,b,source,same⟩
      · right
        simpa only [paired.frozenEffect.2.1] using older
      · left
        refine ⟨b,?_,same⟩
        rw [paired.frozenEffect.1]
        exact binding_member source
    · exact Or.inl ⟨b,binding_member source,same⟩

#print axioms suspended_cell_map_of_sync
end S4Shape.Callee
