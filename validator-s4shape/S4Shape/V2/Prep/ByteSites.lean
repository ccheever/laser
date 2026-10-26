import S4Shape.V2.Prep.PunctSource
import S4Shape.V2.Prep.SiteData

-- @ref LLP 0002.003#118-s4-the-route — close byte-helper sites from source syntax, deriving all runtime scalar arguments.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

structure SiteSyntax (caller : Function) (mutable : List Name) (entry c : Config)
    (dst : List Name) (name : Name) (args : List CallArg) : Prop where
  tasks : ∃ site rest tail, c.todo = .stmt (.call dst name args site) :: rest ∧
    rest = tail ++ entry.todo ∧ tail ≠ []
  destinations : ∀ formal ∈ caller.params.flatMap paramNames, formal ∉ mutable → formal ∉ dst

def AtSiteFacts (caller : Function) (mutable : List Name) (entry c : Config) : Prop :=
  ∃ arg dst, SiteSyntax caller mutable entry c [dst] "at" [.buffer "b",.value (.local arg)] ∧
    caller.locals.find? (·.name == dst) = some ⟨dst,.int .w8 .unsigned .machine,dst⟩

def PunctSiteFacts (caller : Function) (mutable : List Name) (entry c : Config) : Prop :=
  ∃ arg0 arg1 dst, SiteSyntax caller mutable entry c [dst] "punct" [.value (.local arg0),.value (.local arg1)] ∧
    caller.locals.find? (·.name == dst) = some ⟨dst,.int .w32 .unsigned .machine,dst⟩

def AtInputSiteFacts (caller : Function) (mutable : List Name) (entry c : Config) : Prop :=
  ∃ (arg dst : Name) (index : BitVec 64), SiteSyntax caller mutable entry c [dst] "at" [.buffer "b",.value (.local arg)] ∧
    caller.locals.find? (·.name == dst) = some ⟨dst,.int .w8 .unsigned .machine,dst⟩ ∧
    c.frame.read c.state arg = .ok (.bits .w64 index)

theorem at_site_data_of_inputs {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "at" = .ok LaserFragment.fn_944)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (source : Source i.af c) (bufferFormal : Param.buffer ⟨"b","u8",false⟩ ∈ caller.params)
    (rank : 0 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (facts : AtInputSiteFacts caller mutable i.frozen c) :
    PreparedSiteData i atRow writes mutable c d := by
  obtain ⟨arg,dst,index,syntax_,declared,read⟩ := facts
  obtain ⟨site,rest,tail,pending,restEq,nonempty⟩ := syntax_.tasks
  have live := (sync_live_frames i paired).1
  obtain ⟨bd,destination,decl⟩ := Hoare.binding_of_decl live.shape declared
  apply scalar_site_data i paired atRow (by rfl) lookup (by rfl) (by rfl) rfl
    (by intros; exact id) pending tail nonempty restEq syntax_.destinations
  exact at_prepared_pair_of_sync interface lookup i paired source bufferFormal rank footprint
    arg dst index bd read destination (congrArg Local.ty decl) pending

theorem at_site_data_of_syntax {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "at" = .ok LaserFragment.fn_944)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (frozen : FrozenReturns caller P writes mutable)
    (source : Source i.af c) (bufferFormal : Param.buffer ⟨"b","u8",false⟩ ∈ caller.params)
    (rank : 0 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (facts : AtSiteFacts caller mutable i.frozen c) :
    PreparedSiteData i atRow writes mutable c d := by
  obtain ⟨arg,dst,syntax_,declared⟩ := facts
  obtain ⟨site,rest,tail,pending,restEq,nonempty⟩ := syntax_.tasks
  obtain ⟨entered,prepared⟩ := frozen_call_prepared_of_sync i paired old frozen pending
  obtain ⟨index,read⟩ := at_argument_of_prepared prepared
  have live := (sync_live_frames i paired).1
  obtain ⟨bd,destination,decl⟩ := Hoare.binding_of_decl live.shape declared
  apply scalar_site_data i paired atRow (by rfl) lookup (by rfl) (by rfl) rfl
    (by intros; exact id) pending tail nonempty restEq syntax_.destinations
  exact at_prepared_pair_of_sync interface lookup i paired source bufferFormal rank footprint
    arg dst index bd read destination (congrArg Local.ty decl) pending

theorem punct_site_data_of_syntax {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "punct" = .ok LaserFragment.fn_951)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (frozen : FrozenReturns caller P writes mutable)
    (rank : 0 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (facts : PunctSiteFacts caller mutable i.frozen c) :
    PreparedSiteData i punctRow writes mutable c d := by
  obtain ⟨arg0,arg1,dst,syntax_,declared⟩ := facts
  obtain ⟨site,rest,tail,pending,restEq,nonempty⟩ := syntax_.tasks
  obtain ⟨entered,prepared⟩ := frozen_call_prepared_of_sync i paired old frozen pending
  have live := (sync_live_frames i paired).1
  obtain ⟨left,right,read0,read1⟩ := punct_arguments_of_prepared (c := {c with todo := rest}) (fun b member => (live.bounds b member).1) prepared
  obtain ⟨bd,destination,decl⟩ := Hoare.binding_of_decl live.shape declared
  apply scalar_site_data i paired punctRow (by rfl) lookup (by rfl) (by rfl) rfl
    (by intros; exact id) pending tail nonempty restEq syntax_.destinations
  exact punct_prepared_pair_of_sync interface lookup i paired rank footprint arg0 arg1 dst left right bd read0 read1 destination
    (congrArg Local.ty decl) pending

#print axioms at_site_data_of_syntax
#print axioms punct_site_data_of_syntax
end S4Shape.Callee
