import S6.ScanLine.Plain.Contexts

/-!
[inferred] Every field of the frozen layouts has an unsigned primitive source
kind. Successful field reads preserve that family; no helper body is proved.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic source memory return-kind adapter.
-/
namespace S6.ScanLine.Plain
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {context : Surface.Context} {target : Target}

def TyOK : Ty → Prop
  | .bool | .int .w8 .unsigned _ | .int .w32 .unsigned _ | .int .w64 .unsigned .size => True
  | _ => False

theorem layout_fields : ∀ layout ∈ fullLayouts, ∀ field ∈ layout.fields, TyOK field.ty := by
  intro layout member field found
  simp only [fullLayouts,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl
  all_goals simp only [sourceLayout,tokenLayout,refusalLayout,levelLayout,List.mem_cons,List.not_mem_nil,or_false] at found
  all_goals repeat' first | (solve | cases found; trivial) | rcases found with rfl | found
  all_goals trivial

theorem layout_member (lookup : (memoryProgram fullLayouts).layout name = .ok layout) : layout ∈ fullLayouts := by
  unfold Validator.Showcase.FragmentV1.Program.layout at lookup
  cases found : fullLayouts.find? (·.name == name) with
  | none => simp [memoryProgram,found,Option.toExcept] at lookup
  | some result =>
    simp only [memoryProgram,found,Option.toExcept] at lookup
    cases lookup
    exact List.mem_of_find?_eq_some found

theorem lift_ok (run : Surface.lift raw = .ok value) : raw = .ok value := by
  cases raw <;> simp_all [Surface.lift,Except.mapError]

theorem address_field (run : Surface.address fullLayouts context name i field write = .ok (buffer,fld,addr)) : TyOK fld.ty := by
  unfold Surface.address at run
  obtain ⟨descriptor,_,run⟩ := except_bind_ok run
  obtain ⟨tuple,access,run⟩ := except_bind_ok run
  rcases tuple with ⟨b,f,a,ok⟩
  have typed : TyOK f.ty := by
    have access := lift_ok access
    unfold accessAddress at access
    obtain ⟨descriptor,_,access⟩ := except_bind_ok access
    obtain ⟨layout,lookup,access⟩ := except_bind_ok access
    have member := layout_member lookup
    cases found : layout.fields.find? (·.name == field) with
    | none =>
      simp only [found,Option.toExcept,Bind.bind,Except.bind] at access
      split at access <;> cases access
    | some result =>
      have typed := layout_fields layout member result (List.mem_of_find?_eq_some found)
      simp only [found,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure] at access
      repeat' first
        | (solve | cases access)
        | (solve | cases access <;> exact typed)
        | (split at access <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure,Prod.mk.injEq,Except.ok.injEq])
  repeat' first
    | (solve | cases run)
    | (solve | cases run <;> exact typed)
    | (split at run <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure,Prod.mk.injEq,Except.ok.injEq])

theorem field_value (ty : TyOK fieldTy) (run : fieldValue fieldTy (fieldTy.read memory addr) = .ok value) : ValueOK value := by
  cases fieldTy with
  | bool => cases run; trivial
  | lane128 => contradiction
  | int width sign tag =>
    cases width <;> cases sign <;> cases tag <;> simp only [TyOK] at ty
    all_goals try contradiction
    all_goals cases run; exact ⟨rfl,rfl⟩

theorem read_field (run : readField fullLayouts context b i field = .ok value) : ValueOK value := by
  obtain ⟨tuple,address,read⟩ := except_bind_ok run
  rcases tuple with ⟨buffer,fld,addr⟩
  exact field_value (address_field address) read

def TargetOK : Target → Prop
  | .memory _ fld _ => TyOK fld.ty
  | _ => True

theorem target_read (contextOK : ContextOK context) (targetOK : TargetOK target)
    (run : target.read context = .ok value) : ValueOK value := by
  cases target with
  | «local» name => exact context_read contextOK run
  | memory buffer field address => exact field_value targetOK run
  | field name field =>
    obtain ⟨record,read,selected⟩ := except_bind_ok run
    exact False.elim (get_field_impossible (context_read contextOK read) selected)

end S6.ScanLine.Plain
