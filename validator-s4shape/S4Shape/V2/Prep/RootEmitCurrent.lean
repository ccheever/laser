import S4Shape.V2.Prep.ResourceRows

-- @ref LLP 0002.003#118-s4-the-route — derive root emit's complete preparation resources and write inclusion from the existing S3 Current invariant and real credit.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
variable {a : EntryInput} {entry c : Config} {s : LexState}
  {count kind begin finish col available : Nat}

 theorem root_emit_facts_from_current
    (policy : SourceCallPolicy LaserFragment.fn_935 [] rootCallNames entry c)
    (current : RootSplit.Current a c s count)
    (credit : Credit a s.ntok available)
    (kindBound : kind ≤ 41) (ordered : begin ≤ finish) (upper : finish ≤ a.n)
    (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ a.n+1)
    (space : s.nref = 0 → 1 ≤ available)
    (arguments : Inputs c [(arg0,u32 kind),(arg1,u64 begin),(arg2,u64 finish),(arg3,u64 col)])
    (pending : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
      .value (.local arg2),.value (.local arg3),.inout (LexState.names "s@5117")] site) :: rest) :
    EmitSiteFacts .root a entry c (rootWrites a) := by
  obtain ⟨_,suffix,nonempty,restEq⟩ := policy _ _ _ _ _ pending
  have covered : ∀ addr, TokenRange a s.ntok (if s.nref = 0 then 1 else 0) addr → rootWrites a addr := by
    intro addr wrote
    apply Or.inl
    exact token_subrange (first := 0) (Nat.zero_le _) (by have := credit.1; split <;> omega) addr wrote
  refine ⟨s,kind,begin,finish,col,available,arg0,arg1,arg2,arg3,current.2.2.2.1,current.2.2.2.2.2.1,
    credit,kindBound,ordered,upper,colLower,colUpper,space,current.2.2.2.2.1.append.1,?_,?_,?_,?_,?_,covered⟩
  · exact arguments (arg0,u32 kind) (by simp)
  · exact arguments (arg1,u64 begin) (by simp)
  · exact arguments (arg2,u64 finish) (by simp)
  · exact arguments (arg3,u64 col) (by simp)
  · exact ⟨site,rest,suffix,pending,restEq,nonempty⟩

#print axioms root_emit_facts_from_current
end S4Shape.Callee
