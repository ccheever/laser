import S4Shape.Callee.MemoryAtoms
import S4Shape.Callee.ControlEval

-- @ref LLP 0002.003#118-s4-the-route — explicit access propositions replay their initialized-byte tests without recording accesses.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic (bind_ok)
open V2.ScanValues (DeclaredBuffer)
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P} {buffer : Name}

def AccessChecksReady (fn : Function) (a : EntryInput) (f : Frame) (s : State)
    (buffer : Name) (expr : Expr) (fields : List Name) (write : Bool) (site : Site) : Prop :=
  DeclaredBuffer fn buffer ∧ ExprSupported fn expr ∧
  ∀ field ∈ fields, ∀ b fld addr ok,
    Showcase.FragmentV1.accessAddress lexerS3 f s buffer expr field write = .ok (b,fld,addr,ok) →
    AccessAllowed lexerS3 a s ⟨b.region,b.role,write,addr,fld.ty.bytes,site⟩ ∧
      b.role ≠ .frames ∧ b.region ≠ "$image"

theorem Sync.accessChecks (interface : SameInterface q) (pair : Sync writes mutable i c d)
    (ready : AccessChecksReady fn i.af c.frame c.state buffer expr fields write site)
    (evaluated : fields.mapM (fun field => Showcase.FragmentV1.accessAddress lexerS3 c.frame c.state buffer expr field write) =
      .ok addresses) :
    fields.mapM (fun field => Showcase.FragmentV1.accessAddress q d.frame d.state buffer expr field write) = .ok addresses := by
  induction fields generalizing addresses with
  | nil => exact evaluated
  | cons field fields ih =>
    simp only [List.mapM_cons] at evaluated ⊢
    obtain ⟨⟨b,fld,addr,ok⟩,address,evaluated⟩ := bind_ok.mp evaluated
    obtain ⟨rest,values,evaluated⟩ := bind_ok.mp evaluated
    have permitted := ready.2.2 field (by simp) b fld addr ok address
    have target := pair.accessAddress interface ready.1 ready.2.1
      permitted.1 permitted.2.1 permitted.2.2 address
    have tail := ih ⟨ready.1,ready.2.1,fun f member => ready.2.2 f (by simp [member])⟩ values
    rw [target,tail]
    simpa only [Bind.bind,Except.bind] using evaluated

theorem sync_checkAccess (interface : SameInterface q) (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (todoF : c.todo = .stmt (.checkAccess buffer expr fields write check) :: (active ++ i.frozen.todo))
    (todoV : d.todo = .stmt (.checkAccess buffer expr fields write check) :: (active ++ i.variant.todo))
    (ready : AccessChecksReady fn i.af c.frame c.state buffer expr fields write check.site)
    (fieldsNonempty : fields.isEmpty = false)
    (evaluated : fields.mapM (fun field => Showcase.FragmentV1.accessAddress lexerS3 c.frame c.state buffer expr field write) =
      .ok addresses)
    (valid : addresses.all (fun (_,_,_,ok) => ok) = true) :
    ∃ t u, step lexerS3 c = .next t ∧ Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  have target := pair.accessChecks interface ready evaluated
  have first : step lexerS3 c = .next {c with todo := active ++ i.frozen.todo} := by
    simp only [step,perform,performStmt,todoF,fieldsNonempty,evaluated,valid,
      Bool.false_eq_true,ite_false,ite_true,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have second : step q d = .next {d with todo := active ++ i.variant.todo} := by
    simp only [step,perform,performStmt,todoV,fieldsNonempty,target,valid,
      Bool.false_eq_true,ite_false,ite_true,Bind.bind,Except.bind,Pure.pure,Except.pure]
  obtain ⟨u,prefix_,related⟩ := sync_todo writes mutable i pair active nonempty supported first second
  exact ⟨_,u,first,prefix_,related⟩

#print axioms Sync.accessChecks
#print axioms sync_checkAccess
end S4Shape.Callee
