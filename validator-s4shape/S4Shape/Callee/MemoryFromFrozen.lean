import S4Shape.Callee.Ordinary
import S4Shape.Callee.FrozenPrefixes
import Validator.Lower.FragmentV1.Simulation.Statements.Data.Access

-- @ref LLP 0002.003#118-s4-the-route — infer atomic replay premises from the actual frozen next step and its summary prefix.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open V2.ScanValues (DeclaredBuffer)
open Lower.FragmentV1.Simulation.Statements (load_allowed store_allowed)
open Lower.FragmentV1.Simulation.Statements.Data (access_source)
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P}

theorem todo_update_eq {c : Config} (todo : c.todo = tasks) : {c with todo := tasks} = c := by
  rw [← todo]

def UsedDescriptors (i : Invocation q fn fn P) : Prop :=
  ∀ name ∈ syntaxBuffers fn.body, ∀ b, i.frozen.frame.buffer name = .ok b →
    b.role ≠ .frames ∧ b.region ≠ "$image"

theorem sync_load_of_frozen_next (interface : SameInterface q) (regions : UsedRegions i)
    (descriptors : UsedDescriptors i) (pair : Sync writes mutable i c d)
    (run : FrozenRun fn i.af i.frozen (writes i.af i.frozen) mutable)
    (reached : Steps lexerS3 count {i.frozen with todo := .stmt fn.body :: i.frozen.todo} c)
    (bound : count < run.count) (next : step lexerS3 c = .next t)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (todoF : c.todo = .stmt (.load name buffer expr field check) :: (active ++ i.frozen.todo))
    (todoV : d.todo = .stmt (.load name buffer expr field check) :: (active ++ i.variant.todo))
    (declared : DeclaredBuffer fn buffer) (used : buffer ∈ syntaxBuffers fn.body)
    (expression : ExprSupported fn expr)
    (allowedName : name ∈ fn.params.flatMap paramNames → name ∈ mutable) :
    ∃ u, Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  have actual : step lexerS3 {c with todo := .stmt (.load name buffer expr field check) ::
      (active ++ i.frozen.todo)} = .next t := by rw [todo_update_eq todoF]; exact next
  obtain ⟨b,fld,addr,state,address,written,shape,allowed⟩ := load_allowed lexerS3 i.af c t _
    name buffer expr field check actual (frozen_next_safe run reached bound next)
  obtain ⟨layout,width,bits,lookup,rest⟩ := access_source (ir := c) address
  have lookupEntry : i.frozen.frame.buffer buffer = .ok b := by
    simpa only [pair.frozenEffect.1] using lookup
  obtain ⟨role,image⟩ := descriptors buffer used b lookupEntry
  obtain ⟨binding,found,member,named,typed,updated⟩ :=
    Lower.FragmentV1.Simulation.Frames.write_effect _ _ _ _ _ written
  obtain ⟨actualT,u,first,prefix_,related⟩ := sync_load interface (regions buffer used b lookupEntry)
    pair active nonempty supported todoF todoV declared expression address allowed role image found typed allowedName
  have same : actualT = t := Transition.next.inj (first.symm.trans next)
  exact ⟨u,prefix_,same ▸ related⟩

theorem sync_store_of_frozen_next (interface : SameInterface q) (regions : UsedRegions i)
    (descriptors : UsedDescriptors i) (pair : Sync writes mutable i c d)
    (run : FrozenRun fn i.af i.frozen (writes i.af i.frozen) mutable)
    (reached : Steps lexerS3 count {i.frozen with todo := .stmt fn.body :: i.frozen.todo} c)
    (bound : count < run.count) (next : step lexerS3 c = .next t)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (todoF : c.todo = .stmt (.store buffer expr field valueExpr check) :: (active ++ i.frozen.todo))
    (todoV : d.todo = .stmt (.store buffer expr field valueExpr check) :: (active ++ i.variant.todo))
    (declared : DeclaredBuffer fn buffer) (used : buffer ∈ syntaxBuffers fn.body)
    (expression : ExprSupported fn expr) (valueSupport : ExprSupported fn valueExpr) :
    ∃ u, Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  have actual : step lexerS3 {c with todo := .stmt (.store buffer expr field valueExpr check) ::
      (active ++ i.frozen.todo)} = .next t := by rw [todo_update_eq todoF]; exact next
  obtain ⟨b,fld,addr,value,address,evaluated,typed,shape,allowed⟩ := store_allowed lexerS3 i.af c t _
    buffer expr field valueExpr check actual (frozen_next_safe run reached bound next)
  obtain ⟨layout,width,bits,lookup,rest⟩ := access_source (ir := c) address
  have lookupEntry : i.frozen.frame.buffer buffer = .ok b := by
    simpa only [pair.frozenEffect.1] using lookup
  obtain ⟨role,image⟩ := descriptors buffer used b lookupEntry
  have covered : ∀ j, j < fld.ty.bytes → writes i.af i.frozen (addr + BitVec.ofNat 64 j) :=
    frozen_logged_write_covered run reached bound next (by rw [shape]; rfl) rfl
  obtain ⟨actualT,u,first,prefix_,related⟩ := sync_store interface (regions buffer used b lookupEntry)
    pair active nonempty supported todoF todoV declared expression valueSupport address allowed role image evaluated typed covered
  have same : actualT = t := Transition.next.inj (first.symm.trans next)
  exact ⟨u,prefix_,same ▸ related⟩

#print axioms sync_load_of_frozen_next
#print axioms sync_store_of_frozen_next
end S4Shape.Callee
