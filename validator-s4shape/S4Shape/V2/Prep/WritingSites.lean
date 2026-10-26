import S4Shape.V2.Prep.BorrowedSites
import S4Shape.V2.Prep.ByteSites
import S4Shape.V2.Prep.TemplateEntry

-- @ref LLP 0002.003#118-s4-the-route — reduce writing call sites to original frozen resources and entry-time write inclusion.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

structure EmitSiteFacts (parent : EmitParent) (a : EntryInput) (entry c : Config) (writes : Addr → Prop) : Prop where
  resources : ∃ (s : LexState) (kind begin finish col available : Nat) (arg0 arg1 arg2 arg3 : Name),
    s.Bounded a ∧ TokenPrefix a c s.ntok ∧ Credit a s.ntok available ∧ kind ≤ 41 ∧ begin ≤ finish ∧ finish ≤ a.n ∧
    1 ≤ col ∧ col+(finish-begin) ≤ a.n+1 ∧ (s.nref = 0 → 1 ≤ available) ∧ Inputs c (s.values parent.stem) ∧
    c.frame.read c.state arg0 = .ok (u32 kind) ∧ c.frame.read c.state arg1 = .ok (u64 begin) ∧
    c.frame.read c.state arg2 = .ok (u64 finish) ∧ c.frame.read c.state arg3 = .ok (u64 col) ∧
    (∃ site rest tail, c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
      .value (.local arg2),.value (.local arg3),.inout (LexState.names parent.stem)] site) :: rest ∧ rest = tail ++ entry.todo ∧ tail ≠ []) ∧
    (∀ addr, TokenRange a s.ntok (if s.nref = 0 then 1 else 0) addr → writes addr)

theorem emit_site_data_of_facts {writes : EntryInput → Config → Addr → Prop}
    (parent : EmitParent) (interface : SameInterface q) (lookup : q.function "emit" = .ok V2.shapeEmit)
    (i : Invocation q parent.fn parent.fn P) (paired : Sync writes mutable i c d)
    (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (mutableNtok : parent = .scan → "s@1319.ntok" ∈ mutable) (tokens : Tokens i.af c)
    (facts : EmitSiteFacts parent i.af i.frozen c (writes i.af i.frozen)) :
    PreparedSiteData i compactEmitRow writes mutable c d := by
  obtain ⟨s,kind,begin,finish,col,available,arg0,arg1,arg2,arg3,bounded,prefix_,credit,kindBound,ordered,finishBound,
    colLower,colUpper,space,inputs,read0,read1,read2,read3,⟨site,rest,tail,pending,restEq,nonempty⟩,covered⟩ := facts.resources
  exact emit_site_data parent interface lookup i paired footprint mutableNtok s kind begin finish col available tokens bounded prefix_ credit
    kindBound ordered finishBound colLower colUpper space inputs arg0 arg1 arg2 arg3 read0 read1 read2 read3 pending tail nonempty restEq covered

structure TemplateSiteFacts (caller : Function) (mutable : List Name) (a : EntryInput) (entry c : Config) (writes : Addr → Prop) : Prop where
  resources : ∃ arg0 arg1 arg2 dst0 dst1 start limit committed scratch slots,
    SiteSyntax caller mutable entry c [dst0,dst1] "template_end"
      [.buffer "b",.value (.local arg0),.value (.local arg1),.value (.local arg2),.buffer "toks"] ∧
    caller.locals.find? (·.name == dst0) = some ⟨dst0,.bool,dst0⟩ ∧
    caller.locals.find? (·.name == dst1) = some ⟨dst1,.int .w64 .unsigned .size,dst1⟩ ∧ dst0 ≠ dst1 ∧
    c.frame.read c.state arg0 = .ok (u64 start) ∧ c.frame.read c.state arg1 = .ok (u64 limit) ∧ c.frame.read c.state arg2 = .ok (u64 scratch) ∧
    start < limit ∧ limit ≤ a.n ∧ limit+1 ≤ a.n+64 ∧ TemplateTail a committed scratch slots ∧ limit-start ≤ slots ∧ TokenPrefix a c committed ∧
    (∀ addr, TokenRange a scratch (limit-start) addr → writes addr)

theorem template_site_data_of_facts {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "template_end" = .ok LaserFragment.fn_947)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (source : Source i.af c) (tokens : Tokens i.af c)
    (bufferFormal : Param.buffer ⟨"b","u8",false⟩ ∈ caller.params)
    (tokensFormal : Param.buffer ⟨"toks","Token",true⟩ ∈ caller.params)
    (rank : 1 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (facts : TemplateSiteFacts caller mutable i.af i.frozen c (writes i.af i.frozen)) :
    PreparedSiteData i templateRow writes mutable c d := by
  obtain ⟨arg0,arg1,arg2,dst0,dst1,start,limit,committed,scratch,slots,syntax_,declared0,declared1,different,
    read0,read1,read2,lower,upper,padding,storage,room,prefix_,covered⟩ := facts.resources
  obtain ⟨site,rest,tail,pending,restEq,nonempty⟩ := syntax_.tasks
  have live := (sync_live_frames i paired).1
  obtain ⟨bd0,destination0,decl0⟩ := Hoare.binding_of_decl live.shape declared0
  obtain ⟨bd1,destination1,decl1⟩ := Hoare.binding_of_decl live.shape declared1
  obtain ⟨setup,sameF,sameV,aligned,tail',restF,restV,writesEq⟩ := template_prepared_pair_of_sync interface lookup i paired source tokens
    bufferFormal tokensFormal rank footprint arg0 arg1 arg2 dst0 dst1 start limit committed scratch slots lower upper padding storage room prefix_
    bd0 bd1 read0 read1 read2 destination0 destination1 different (congrArg Local.ty decl0) (congrArg Local.ty decl1) pending
  have actualRest := (setup.frozen.head_eq pending).2.2.2.2
  have sameTail : tail' = tail := List.append_cancel_right (restF.symm.trans (actualRest.trans restEq))
  subst tail'
  obtain ⟨policyF,policyV⟩ := prepared_pair_scalar_policies i paired setup pending (by rfl) lookup (by rfl) (by rfl) syntax_.destinations
  refine ⟨setup,sameF,sameV,aligned,rfl,tail,nonempty,restF,restV,policyF,policyV,?_⟩
  intro addr written
  change templateWrites setup.entry.af setup.entry.frozen addr at written
  rw [writesEq] at written
  exact covered addr written

#print axioms emit_site_data_of_facts
#print axioms template_site_data_of_facts
end S4Shape.Callee
