import SInline.RootScalarResources
import S4Shape.V2.RootJoint.CallsReadEntry
import S4Shape.V2.Prep.Borrows

-- @ref LLP 0002.003#118-s4-the-route — isolate borrowed helper entries with a map of their inout cells, without owning dead suspended root cells.
namespace SInline.BorrowedEntries
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape
open S4Shape.Callee
open S4Shape.V2.RootJoint.CallsReadTransport
variable {q : Program}
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private def BorrowEdge (fn : Function) (c d : Config) (x y : Nat) : Prop :=
  ∃ name ∈ inoutNames fn, ∃ b e, c.frame.binding name = .ok b ∧ d.frame.binding name = .ok e ∧ b.cell = x ∧ e.cell = y

private theorem edge_functional (distinct : CellDistinct c.frame)
    (first : BorrowEdge fn c d x y) (second : BorrowEdge fn c d x z) : y = z := by
  obtain ⟨name,_,b,e,source,target,rfl,rfl⟩ := first
  obtain ⟨other,_,b',e',source',target',same,rfl⟩ := second
  have eq := cell_injective distinct (binding_member source) (binding_member source') same.symm
  have names : name = other := (binding_name source).symm.trans
    ((congrArg (fun b : Binding => b.decl.name) eq).trans (binding_name source'))
  subst other
  exact congrArg Binding.cell (Except.ok.inj (target.symm.trans target'))

private theorem edge_injective (distinct : CellDistinct d.frame)
    (first : BorrowEdge fn c d x z) (second : BorrowEdge fn c d y z) : x = y := by
  obtain ⟨name,_,b,e,source,target,rfl,rfl⟩ := first
  obtain ⟨other,_,b',e',source',target',rfl,same⟩ := second
  have eq := cell_injective distinct (binding_member target) (binding_member target') same.symm
  have names : name = other := (binding_name target).symm.trans
    ((congrArg (fun b : Binding => b.decl.name) eq).trans (binding_name target'))
  subst other
  exact congrArg Binding.cell (Except.ok.inj (source.symm.trans source'))

noncomputable def borrowed_entries (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup q vn d baseV)
    (readyF : FrameReady fn baseF) (readyV : FrameReady vn baseV) (modes : vn.params = fn.params)
    (distinctV : distinct (d.frame.buffers.map (·.name)) = true)
    (formals : ∀ name ∈ fn.params.flatMap paramNames, baseF.frame.read baseF.state name = baseV.frame.read baseV.state name)
    (buffers : ∀ spec, Param.buffer spec ∈ fn.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name)
    (constants : ∀ pool ∈ lexerS3.constants, baseF.frame.buffer pool.name = baseV.frame.buffer pool.name)
    (roots : ∀ name ∈ inoutNames fn, ∀ b e, baseF.frame.binding name = .ok b →
      baseV.frame.binding name = .ok e → b.decl.root = e.decl.root)
    (memory : PublicEqual (Public a) baseF baseV) :
    EntryPair fn vn (Public a) (withCallers [] baseF) (withCallers [] baseV) := by
  classical
  let owns := fun x => ∃ y, BorrowEdge fn baseF baseV x y
  let rename := fun x => if h : owns x then Classical.choose h else 0
  have selected : ∀ x, ∀ h : owns x, BorrowEdge fn baseF baseV x (rename x) := by
    intro x h
    simpa only [rename,dite_eq_left h] using Classical.choose_spec h
  have formalName : ∀ name ∈ inoutNames fn, name ∈ fn.params.flatMap paramNames := by
    intro name member
    obtain ⟨param,member,named⟩ := List.mem_flatMap.mp member
    cases param with
    | value n => cases named
    | buffer spec => cases named
    | inout names => exact List.mem_flatMap.mpr ⟨Param.inout names,member,named⟩
  have inouts : ∀ name ∈ inoutNames fn, ∃ b e, baseF.frame.binding name = .ok b ∧
      baseV.frame.binding name = .ok e ∧ owns b.cell ∧ rename b.cell = e.cell := by
    intro name member
    obtain ⟨b,source⟩ := frameReady_formal_bindings readyF name (formalName name member)
    obtain ⟨e,target⟩ := frameReady_formal_bindings readyV name (by rw [modes]; exact formalName name member)
    have edge : BorrowEdge fn baseF baseV b.cell e.cell := ⟨name,member,b,e,source,target,rfl,rfl⟩
    have owned : owns b.cell := ⟨e.cell,edge⟩
    exact ⟨b,e,source,target,owned,edge_functional readyF.2.2.2.1 (selected _ owned) edge⟩
  refine {
    frozenReady := ready_callers readyF (by simp)
    variantReady := ready_callers readyV (by simp)
    parameterModes := modes
    frozenBindings := frozen.bindings
    variantBindings := variant.bindings
    variantBufferDistinct := variant.buffer_distinct distinctV
    variantPrivateFresh := by intro caller member; cases member
    variantCallerBounds := by intro caller member; cases member
    formals := formals
    buffers := buffers
    constants := constants
    aliases := alias_equal_of_ready (ready_callers readyF (by simp)) (ready_callers readyV (by simp)) roots
    memory := memory
    cells := {
      owns := owns
      rename := rename
      injective := fun x y ownX ownY equal => edge_injective readyV.2.2.2.1
        (selected x ownX) (equal ▸ selected y ownY)
      callers := by intro caller member; cases member
      inouts := by intro names formal name member; exact inouts name (List.mem_flatMap.mpr ⟨.inout names,formal,member⟩)
      bounds := ?_
      values := ?_
      publicOnly := ?_
      frozenSeparation := ?_
      variantSeparation := ?_ } }
  · intro cell owned
    obtain ⟨name,_,b,e,source,target,rfl,mapped⟩ := selected cell owned
    exact ⟨(readyF.2.2.2.2.1 b (binding_member source)).1,by rw [←mapped]; exact (readyV.2.2.2.2.1 e (binding_member target)).1⟩
  · intro cell owned
    obtain ⟨name,member,b,e,source,target,rfl,mapped⟩ := selected cell owned
    have same := formals name (formalName name member)
    simp only [Frame.read,source,target,Bind.bind,Except.bind] at same
    cases first : baseF.state.cells b.cell <;> cases second : baseV.state.cells e.cell <;>
      simp_all [Option.toExcept,withCallers]
  · intro cell owned
    obtain ⟨name,member,b,e,source,target,rfl,_⟩ := selected cell owned
    exact Or.inr ⟨name,member,b,source,rfl⟩
  · intro b member owned
    obtain ⟨name,formal,e,v,source,_,same,_⟩ := selected b.cell owned
    have eq := cell_injective readyF.2.2.2.1 member (binding_member source) same.symm
    simpa only [eq,binding_name source] using formal
  · intro b member cell owned hit
    obtain ⟨name,formal,e,v,_,target,_,same⟩ := selected cell owned
    have eq := cell_injective readyV.2.2.2.1 member (binding_member target) (hit.symm.trans same.symm)
    simpa only [eq,binding_name target] using formal

#print axioms borrowed_entries
end SInline.BorrowedEntries
