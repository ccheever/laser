import S4Shape.Callee.PrepSites
import S4Shape.V2.Prep.AtEntry

-- @ref LLP 0002.003#118-s4-the-route — assemble finite scalar-call policies from the actual pending syntax.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false

theorem CallSetup.head_eq {dst : List Name} {name : Name} {args : List CallArg} {site : Site} {rest : List Task} (setup : CallSetup p fn caller base)
    (pending : caller.todo = .stmt (.call dst name args site) :: rest) :
    setup.destinations = dst ∧ setup.name = name ∧ setup.arguments = args ∧ setup.site = site ∧ setup.rest = rest := by
  have heads := List.cons.inj (setup.todo.symm.trans pending)
  have statement := Task.stmt.inj heads.1
  have fields := Stmt.call.inj statement
  exact ⟨fields.1,fields.2.1,fields.2.2.1,fields.2.2.2,heads.2⟩

theorem prepared_pair_scalar_policies {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (setup : PreparedPair q fn vn Q c d)
    (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (lookupF : lexerS3.function name = .ok fn) (lookupV : q.function name = .ok vn)
    (noInoutsF : inoutNames fn = []) (noInoutsV : inoutNames vn = [])
    (destinations : ∀ formal ∈ caller.params.flatMap paramNames, formal ∉ mutable → formal ∉ dst) :
    ReadonlyPolicy setup.frozen caller mutable calleeMutable ∧
    ReadonlyPolicy setup.variant caller mutable calleeMutable := by
  have source := setup.frozen.head_eq pending
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  have target := setup.variant.head_eq pendingV
  apply readonlyPolicy_pair_of_sync i paired setup
  · intro actual lookup
    rw [source.2.1,lookupF] at lookup
    cases lookup
    exact noInoutsF
  · intro actual lookup
    rw [target.2.1,lookupV] at lookup
    cases lookup
    exact noInoutsV
  · intro formal member readonly
    rw [source.1]
    exact destinations formal member readonly

def PreparedSiteData (i : Invocation q caller caller P)
    (row : Row) (writes : EntryInput → Config → Addr → Prop) (mutable : List Name) (c d : Config) : Prop :=
  ∃ setup : PreparedPair q row.frozen row.variant row.pre c d,
    setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧ row.variant.results = row.frozen.results ∧
    ∃ tail, tail ≠ [] ∧ setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo ∧
      ReadonlyPolicy setup.frozen caller mutable row.mutable ∧ ReadonlyPolicy setup.variant caller mutable row.mutable ∧
      (∀ addr, row.writes setup.entry.af setup.entry.frozen addr → writes i.af i.frozen addr)

theorem scalar_site_data {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (row : Row) (lookupF : lexerS3.function name = .ok row.frozen) (lookupV : q.function name = .ok row.variant)
    (noInoutsF : inoutNames row.frozen = []) (noInoutsV : inoutNames row.variant = [])
    (results : row.variant.results = row.frozen.results) (readonly : ∀ a c addr, ¬ row.writes a c addr)
    (pending : c.todo = .stmt (.call dst name args site) :: rest)
    (tail : List Task) (nonempty : tail ≠ []) (restEq : rest = tail ++ i.frozen.todo)
    (destinations : ∀ formal ∈ caller.params.flatMap paramNames, formal ∉ mutable → formal ∉ dst)
    (prepared : ∃ setup : PreparedPair q row.frozen row.variant row.pre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo) :
    PreparedSiteData i row writes mutable c d := by
  obtain ⟨setup,sameF,sameV,aligned,tail',restF,restV⟩ := prepared
  have actualRest := (setup.frozen.head_eq pending).2.2.2.2
  have sameTail : tail' = tail := List.append_cancel_right (restF.symm.trans (actualRest.trans restEq))
  subst tail'
  obtain ⟨policyF,policyV⟩ := prepared_pair_scalar_policies i paired setup pending lookupF lookupV noInoutsF noInoutsV destinations
  exact ⟨setup,sameF,sameV,aligned,results,tail,nonempty,restF,restV,policyF,policyV,fun addr impossible => False.elim (readonly _ _ addr impossible)⟩

#print axioms scalar_site_data
end S4Shape.Callee
