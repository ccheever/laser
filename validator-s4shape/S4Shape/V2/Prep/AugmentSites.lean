import S4Shape.V2.Prep.PolicySyntax
import S4Shape.V2.Prep.SourceFamilies

-- @ref LLP 0002.003#118-s4-the-route — remove finite syntax, type and continuation clauses from the source resource rows.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

def SourceCallPolicy (caller : Function) (mutable names : List Name) (entry c : Config) : Prop :=
  ∀ dst name args site rest, c.todo = .stmt (.call dst name args site) :: rest →
    callPolicyAllowed caller mutable names ⟨dst,name,args,site⟩ = true ∧ ∃ tail, tail ≠ [] ∧ rest = tail ++ entry.todo

theorem siteSyntax_of_policy (policy : SourceCallPolicy caller mutable names entry c)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    SiteSyntax caller mutable entry c dst name args := by
  obtain ⟨accepted,tail,nonempty,restEq⟩ := policy _ _ _ _ _ pending
  exact ⟨⟨site,rest,tail,pending,restEq,nonempty⟩,destinations_private_of_policy accepted⟩

def SizeArguments (helper : SizeHelper) (a : EntryInput) (c : Config) : Prop :=
  ∃ arg0 arg1 dst site rest begin finish,
    c.todo = .stmt (.call [dst] helper.row.frozen.name [.buffer "b",.value (.local arg0),.value (.local arg1)] site) :: rest ∧
    c.frame.read c.state arg0 = .ok (u64 begin) ∧ c.frame.read c.state arg1 = .ok (u64 finish) ∧ helper.Admission a c begin finish

def AtArguments (c : Config) : Prop :=
  ∃ arg dst site rest, c.todo = .stmt (.call [dst] "at" [.buffer "b",.value (.local arg)] site) :: rest

def AtInputArguments (c : Config) : Prop :=
  ∃ (arg dst : Name) (index : BitVec 64) (site : Site) (rest : List Task),
    c.todo = .stmt (.call [dst] "at" [.buffer "b",.value (.local arg)] site) :: rest ∧
    c.frame.read c.state arg = .ok (.bits .w64 index)

def PunctArguments (c : Config) : Prop :=
  ∃ arg0 arg1 dst site rest, c.todo = .stmt (.call [dst] "punct" [.value (.local arg0),.value (.local arg1)] site) :: rest

theorem sizeSiteFacts_of_arguments (helper : SizeHelper)
    (policy : SourceCallPolicy caller mutable names entry c) (arguments : SizeArguments helper a c) :
    SizeSiteFacts helper caller mutable a entry c := by
  obtain ⟨arg0,arg1,dst,site,rest,begin,finish,pending,read0,read1,admission⟩ := arguments
  obtain ⟨accepted,tail,nonempty,restEq⟩ := policy _ _ _ _ _ pending
  have declared := single_destination_decl_of_policy accepted (by cases helper <;> rfl : lexerS3.function helper.row.frozen.name = .ok helper.row.frozen)
    (by cases helper <;> rfl : helper.row.frozen.results = [helper.result])
  refine ⟨arg0,arg1,dst,site,rest,tail,begin,finish,pending,restEq,nonempty,declared,read0,read1,admission,?_⟩
  intro formal member readonly
  simpa using destinations_private_of_policy accepted formal member readonly

theorem atSiteFacts_of_arguments (policy : SourceCallPolicy caller mutable names entry c) (arguments : AtArguments c) :
    AtSiteFacts caller mutable entry c := by
  obtain ⟨arg,dst,site,rest,pending⟩ := arguments
  have accepted := (policy _ _ _ _ _ pending).1
  exact ⟨arg,dst,siteSyntax_of_policy policy pending,single_destination_decl_of_policy accepted (by rfl) (by rfl)⟩

theorem atInputSiteFacts_of_arguments (policy : SourceCallPolicy caller mutable names entry c) (arguments : AtInputArguments c) :
    AtInputSiteFacts caller mutable entry c := by
  obtain ⟨arg,dst,index,site,rest,pending,read⟩ := arguments
  have accepted := (policy _ _ _ _ _ pending).1
  exact ⟨arg,dst,index,siteSyntax_of_policy policy pending,single_destination_decl_of_policy accepted (by rfl) (by rfl),read⟩

theorem punctSiteFacts_of_arguments (policy : SourceCallPolicy caller mutable names entry c) (arguments : PunctArguments c) :
    PunctSiteFacts caller mutable entry c := by
  obtain ⟨arg0,arg1,dst,site,rest,pending⟩ := arguments
  have accepted := (policy _ _ _ _ _ pending).1
  exact ⟨arg0,arg1,dst,siteSyntax_of_policy policy pending,single_destination_decl_of_policy accepted (by rfl) (by rfl)⟩

#print axioms sizeSiteFacts_of_arguments
end S4Shape.Callee
