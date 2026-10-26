import S4Shape.V2.RootJoint.CallsScanForwarding
import S4Shape.Callee.PrepEffects

-- @ref LLP 0002.003#118-s4-the-route — restore unchanged root reads outside forwarded scan cells and equal changed reads from the isolated cell map.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem read_outside_forwarding (setup : CallSetup p fn caller base) (lookup : p.function setup.name = .ok fn)
    (live : LiveFrame callerFn caller) (storage : CallStorage setup)
    (forwarded : Forwarding names caller base) (inouts : inoutNames fn = names.map Prod.snd)
    (effect : Effect fn base stopped allowed mutable) (outside : name ∉ names.map Prod.fst) :
    caller.frame.read stopped.state name = caller.frame.read caller.state name := by
  cases binding : caller.frame.binding name with
  | error message => simp only [Frame.read,binding,Bind.bind,Except.bind]
  | ok b =>
    have bound := storage.bounds b (Hoare.binding_member binding)
    have private_ : ∀ e ∈ base.frame.bindings, e.cell ≠ b.cell := by
      intro e member same
      by_cases borrowed : e.decl.name ∈ inoutNames fn
      · rw [inouts] at borrowed
        obtain ⟨pair,paired,formal⟩ := List.mem_map.mp borrowed
        obtain ⟨owner,alias,parent,callee,equal⟩ := forwarded pair paired
        have eEq : alias = e := Except.ok.inj (callee.symm.trans (formal ▸ setup.bindings e member))
        subst alias
        have ownerEq := Hoare.cell_injective live.distinct (Hoare.binding_member parent) (Hoare.binding_member binding) (equal.symm.trans same)
        have named : pair.1 = name := (Hoare.binding_name parent).symm.trans
          ((congrArg (fun b : Binding => b.decl.name) ownerEq).trans (Hoare.binding_name binding))
        exact outside (named ▸ List.mem_map.mpr ⟨pair,paired,rfl⟩)
      · have lower := setup.private_fresh lookup e member borrowed
        omega
    have preserved := effect.2.2.2.2.2.2.1 b.cell (Nat.lt_of_lt_of_le bound setup.nextCell_mono) private_
    simp only [Frame.read,binding,Bind.bind,Except.bind,preserved,storage.oldCells b.cell bound]

 theorem forwarded_reads_equal {t u : Config} (entries : EntryPair fn vn visible baseF baseV)
    (forwardF : Forwarding names callerF baseF) (forwardV : Forwarding names callerV baseV)
    (inouts : names.map Prod.snd = inoutNames fn)
    (cells : ∀ cell, entries.cells.owns cell → t.state.cells cell = u.state.cells (entries.cells.rename cell))
    (member : (name,formal) ∈ names) : callerF.frame.read t.state name = callerV.frame.read u.state name := by
  obtain ⟨b,e,parentF,calleeF,equalF⟩ := forwardF (name,formal) member
  obtain ⟨b',e',parentV,calleeV,equalV⟩ := forwardV (name,formal) member
  have formalMember : formal ∈ inoutNames fn := by rw [←inouts]; exact List.mem_map.mpr ⟨(name,formal),member,rfl⟩
  obtain ⟨bf,bv,source,target,owned,mapped⟩ := mapped_binding entries formalMember
  have eqF : bf = e := Except.ok.inj (source.symm.trans calleeF)
  have eqV : bv = e' := Except.ok.inj (target.symm.trans calleeV)
  subst bf; subst bv
  have same := cells e.cell owned
  rw [mapped,equalF,equalV] at same
  simp only [Frame.read,parentF,parentV,Bind.bind,Except.bind,same]

#print axioms read_outside_forwarding
#print axioms forwarded_reads_equal
end S4Shape.V2.RootJoint.Indentation.Scan
