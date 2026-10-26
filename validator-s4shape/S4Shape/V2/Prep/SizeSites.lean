import S4Shape.V2.Prep.SiteData
import S4Shape.V2.Prep.VendorEntry
import S4Shape.V2.Prep.TrimEntry
import S4Shape.V2.Prep.DeclarationEntry
import S4Shape.V2.Prep.NumberEntry

-- @ref LLP 0002.003#118-s4-the-route — assemble all scalar size-helper sites from their original frozen admissions.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

inductive SizeHelper where
  | ident | vendor | trim | declaration | number

def SizeHelper.row : SizeHelper → Row
  | .ident => identRow V2.shapeIdent
  | .vendor => vendorRow
  | .trim => trimmedRow
  | .declaration => declarationRow
  | .number => numberRow

def SizeHelper.result : SizeHelper → Ty
  | .ident | .vendor | .trim => .int .w64 .unsigned .size
  | .declaration | .number => .bool

def SizeHelper.Admission (helper : SizeHelper) (a : EntryInput) (c : Config) (begin finish : Nat) : Prop :=
  match helper with
  | .number => NumberSlice a c.state.mem begin finish
  | _ => begin ≤ finish ∧ finish ≤ a.n

/-- All fields are facts about the frozen parent. Target preparation and all
caller policies are constructed by size_site_data. -/
structure SizeSiteFacts (helper : SizeHelper) (caller : Function) (mutable : List Name)
    (a : EntryInput) (entry c : Config) : Prop where
  arguments : ∃ arg0 arg1 dst site rest tail begin finish,
    c.todo = .stmt (.call [dst] helper.row.frozen.name [.buffer "b",.value (.local arg0),.value (.local arg1)] site) :: rest ∧
    rest = tail ++ entry.todo ∧ tail ≠ [] ∧
    caller.locals.find? (·.name == dst) = some ⟨dst,helper.result,dst⟩ ∧
    c.frame.read c.state arg0 = .ok (u64 begin) ∧ c.frame.read c.state arg1 = .ok (u64 finish) ∧
    helper.Admission a c begin finish ∧
    (∀ formal ∈ caller.params.flatMap paramNames, formal ∉ mutable → formal ≠ dst)

theorem size_site_data {writes : EntryInput → Config → Addr → Prop}
    (helper : SizeHelper) (interface : SameInterface q)
    (lookup : q.function helper.row.frozen.name = .ok helper.row.variant)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (source : Source i.af c) (pool : Pool i.af c)
    (bufferFormal : Param.buffer ⟨"b","u8",false⟩ ∈ caller.params)
    (rank : callRank helper.row.frozen.name < callRank caller.name)
    (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (facts : SizeSiteFacts helper caller mutable i.af i.frozen c) :
    PreparedSiteData i helper.row writes mutable c d := by
  obtain ⟨arg0,arg1,dst,site,rest,tail,begin,finish,pending,restEq,nonempty,declared,read0,read1,admission,privateDst⟩ := facts.arguments
  have live := (sync_live_frames i paired).1
  obtain ⟨bd,destination,decl⟩ := Hoare.binding_of_decl live.shape declared
  apply scalar_site_data i paired helper.row (by cases helper <;> rfl) lookup
    (by cases helper <;> rfl) (by cases helper <;> rfl) (by cases helper <;> rfl)
    (by cases helper <;> intros <;> exact id) pending tail nonempty restEq
  · intro formal member readonly
    simpa using privateDst formal member readonly
  · cases helper with
    | ident =>
      exact ident_prepared_pair_of_sync interface lookup i paired source bufferFormal rank footprint
        arg0 arg1 dst begin finish admission.1 admission.2 bd read0 read1 destination (congrArg Local.ty decl) pending
    | vendor =>
      exact vendor_prepared_pair_of_sync interface lookup i paired source bufferFormal rank footprint
        arg0 arg1 dst begin finish admission.1 admission.2 bd read0 read1 destination (congrArg Local.ty decl) pending
    | trim =>
      exact trimmed_prepared_pair_of_sync interface lookup i paired source bufferFormal rank footprint
        arg0 arg1 dst begin finish admission.1 admission.2 bd read0 read1 destination (congrArg Local.ty decl) pending
    | declaration =>
      exact decl_prepared_pair_of_sync interface lookup i paired source bufferFormal rank footprint
        arg0 arg1 dst begin finish admission.1 admission.2 bd read0 read1 destination (congrArg Local.ty decl) pending
    | number =>
      exact number_prepared_pair_of_sync interface lookup i paired source bufferFormal rank footprint
        arg0 arg1 dst begin finish pool admission bd read0 read1 destination (congrArg Local.ty decl) pending

#print axioms size_site_data
end S4Shape.Callee
