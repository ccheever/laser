import S4Shape.Callee.LiteWireCallSyntax

-- @ref LLP 0002.003#118-s4-the-route — close unchanged no-call leaves before assembling the scan and root helper families.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem refines_of_no_calls (q : Program) (fn : Function)
    (P : EntryInput → Config → Prop) (writes : EntryInput → Config → Addr → Prop)
    (mutable : List Name) (frozen : FrozenReturns fn P writes mutable)
    (body : BodyRows q fn fn P writes mutable (Sync writes mutable))
    (cert : ordinarySyntaxSupported fn mutable = true)
    (scope : stmtScoped false fn.body = true) (returns : tailReturn fn.body = true)
    (old : ∀ i : Invocation q fn fn P, OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (empty : calls fn.body = []) : FunctionRefines q fn fn P writes mutable := by
  apply refines_of_bodyRows_callSites q ⟨fn,fn,P,writes,mutable⟩ (Sync writes mutable) frozen body
    Empty (fun key => nomatch key) (fun _ => True)
  · intro i budget c d final pair call _ _ _
    exact False.elim (sync_no_call i pair cert scope returns (old i) empty call)
  · intro key
    exact Empty.elim key

theorem punct_refines (interface : SameInterface q) : punctRow.Refines q :=
  refines_of_no_calls q _ _ _ _ punct_frozen (Round3.punct_ordinary_rows interface)
    Round2.punct_syntax Round3.punct_continuation.1 Round3.punct_continuation.2
    (fun i => Round3.punct_oldActivation i.entries.frozenReady) (by decide +kernel)

theorem trimmed_refines (interface : SameInterface q) : trimmedRow.Refines q :=
  refines_of_no_calls q _ _ _ _ trimmed_frozen (Round3.trimmed_ordinary_rows interface)
    Round2.trimmed_syntax Round3.trimmed_continuation.1 Round3.trimmed_continuation.2
    (fun i => Round3.trimmed_oldActivation i.entries.frozenReady) (by decide +kernel)

theorem declaration_refines (interface : SameInterface q) : declarationRow.Refines q :=
  refines_of_no_calls q _ _ _ _ declaration_frozen (Round3.declaration_ordinary_rows interface)
    Round2.declaration_syntax Round3.declaration_continuation.1 Round3.declaration_continuation.2
    (fun i => Round3.declaration_oldActivation i.entries.frozenReady) (by decide +kernel)

def ThresholdPre (a : EntryInput) (c : Config) : Prop :=
  ∃ i : BitVec 64, Entry LaserFragment.fn_937 c c ∧ Pool a c ∧
    Inputs c [("i@265",.bits .w64 i)]

def thresholdRow : Row :=
  ⟨LaserFragment.fn_937,LaserFragment.fn_937,ThresholdPre,(fun _ _ _ => False),[]⟩

theorem threshold_frozen : FrozenReturns LaserFragment.fn_937 ThresholdPre (fun _ _ _ => False) [] := by
  intro a c pre
  obtain ⟨i,entry,pool,inputs⟩ := pre
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    (helper_summaries a).threshold_digit c i LaserFragment.fn_937 (by rfl) c ⟨entry.2.1,entry,pool,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned => exact ⟨⟨vs,t,n,segment,safe,immutable,post.2.2.2⟩⟩

theorem threshold_old (ready : FrameReady LaserFragment.fn_937 c) :
    OldActivation lexerS3 c.frame c.state.nextCell :=
  oldActivation_of_owned_decl (decl := ⟨"i@265",.int .w64 .unsigned .size,"i@265"⟩) ready (by rfl)
    (by rfl) (by decide +kernel)

theorem threshold_syntax : ordinarySyntaxSupported LaserFragment.fn_937 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_937,syntaxBuffers,ordinaryWrites,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append,List.append_nil]
  decide +kernel
theorem threshold_scope : stmtScoped false LaserFragment.fn_937.body = true := by decide +kernel
theorem threshold_return : tailReturn LaserFragment.fn_937.body = true := by decide +kernel
theorem threshold_buffers : bufferUses LaserFragment.fn_937 ["$threshold"] = true := by
  simp only [bufferUses,LaserFragment.fn_937,syntaxBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append,List.append_nil]
  decide +kernel

theorem poolsReady_of_pool (pool : Pool a c) : PoolsReady lexerS3 a c := by
  obtain ⟨base,buffer,member,nowrap,initialized,bytes⟩ := threshold_context pool
  have memberPool : (⟨"$threshold",.constant,base,309,1,false⟩ : Region) ∈ poolRegions lexerS3 a := by
    simp only [entryRegions,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (bad | bad | bad | bad | bad | bad | bad) | member
    all_goals try { exact member }
    all_goals try { have badRole := congrArg Region.role bad; cases badRole }
    exact False.elim ((by decide : "$threshold" ≠ "$image") (congrArg Region.name bad))
  cases found : a.pools.find? (·.name == "$threshold") with
  | none =>
    simp only [poolRegions,threshold_constants,List.filterMap_cons,List.filterMap_nil,
      threshold_name,found,Option.map_none] at memberPool
    cases memberPool
  | some placement =>
    simp only [poolRegions,threshold_constants,List.filterMap_cons,List.filterMap_nil,
      threshold_name,threshold_length,threshold_alignment,found,Option.map_some,List.mem_singleton] at memberPool
    have sameBase : base = placement.base := congrArg Region.base memberPool
    subst base
    intro constant member
    have equal : constant = thresholdPool := by simpa only [threshold_constants,List.mem_singleton] using member
    subst constant
    refine ⟨placement,by simpa only [threshold_name] using found,?_,?_⟩
    · simpa only [threshold_name,threshold_length] using buffer
    · intro j bound
      have small : j < 309 := by simpa only [threshold_length] using bound
      refine ⟨?_,initialized j small⟩
      simpa only [poolDigit,List.getElem?_eq_getElem bound,Option.getD_some,
        getElem!_pos thresholdPool.bytes j bound] using bytes j small

theorem threshold_body (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_937 LaserFragment.fn_937 ThresholdPre
      (fun _ _ _ => False) [] (Sync (fun _ _ _ => False) []) := by
  apply body_rows_of_ordinary interface
  · apply bodySupported_of_no_return_buffers
    simp only [LaserFragment.fn_937,returnBuffers,V2.ScanValues.exprBuffers,
      List.flatMap_cons,List.flatMap_nil,List.nil_append,List.append_nil]
  · intro i
    obtain ⟨index,entry,pool,inputs⟩ := i.pre
    exact usedRegions_of_agree (publicRegionsAgree_of_pools interface (poolsReady_of_pool pool))
  · intro i
    apply ordinarySource_of_bound_coverage (fun _ _ _ => False) [] i threshold_frozen
      (localPrefixBound_of_oldActivation _ _ i (threshold_old i.entries.frozenReady))
    apply boundedOrdinarySource_of_syntax i threshold_syntax threshold_scope threshold_return
      (threshold_old i.entries.frozenReady)
    · intro name member b lookup
      have named : name = "$threshold" := List.mem_singleton.mp (bufferUses_sound threshold_buffers member)
      subst name
      obtain ⟨index,entry,context,inputs⟩ := i.pre
      obtain ⟨base,buffer,rest⟩ := threshold_context context
      rw [buffer] at lookup
      cases lookup
      constructor <;> simp
    · obtain ⟨index,entry,pool,inputs⟩ := i.pre
      exact usedAuthority_of_context pool.1

theorem threshold_refines (interface : SameInterface q) : thresholdRow.Refines q :=
  refines_of_no_calls q _ _ _ _ threshold_frozen (threshold_body interface)
    threshold_syntax threshold_scope threshold_return
    (fun i => threshold_old i.entries.frozenReady) (by decide +kernel)

def FramePre (a : EntryInput) (c : Config) : Prop :=
  ∃ committed scratch slots index : Nat, ∃ depth : BitVec 32,
    Entry LaserFragment.fn_946 c c ∧ Tokens a c ∧ TemplateTail a committed scratch slots ∧
    scratch ≤ index ∧ index < scratch+slots ∧ TokenPrefix a c committed ∧
    Inputs c [("at@1288",u64 index),("depth@1298",.bits .w32 depth)]

def frameWrites (a : EntryInput) (c : Config) := TokenRange a (localNat c "at@1288") 1
def frameRow : Row := ⟨LaserFragment.fn_946,LaserFragment.fn_946,FramePre,frameWrites,[]⟩

theorem frame_frozen : FrozenReturns LaserFragment.fn_946 FramePre frameWrites [] := by
  intro a c pre
  obtain ⟨committed,scratch,slots,index,depth,entry,tokens,tail,lower,upper,prefix_,inputs⟩ := pre
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    (helper_summaries a).frame c committed scratch slots index depth LaserFragment.fn_946 (by rfl) c
      ⟨entry.2.1,entry,tokens,tail,lower,upper,prefix_,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    have indexValue : localNat c "at@1288" = index := by
      have read := inputs ("at@1288",u64 index) (by simp)
      simp only [localNat,read,u64]
      have capacity := tokens.1.1.2.2.1
      have room := tail.2.1
      exact Nat.mod_eq_of_lt (by omega)
    refine ⟨⟨vs,t,n,segment,safe,immutable,?_⟩⟩
    simpa only [frameWrites,indexValue] using post.2.1

theorem frame_old (ready : FrameReady LaserFragment.fn_946 c) :
    OldActivation lexerS3 c.frame c.state.nextCell :=
  oldActivation_of_owned_decl (decl := ⟨"at@1288",.int .w64 .unsigned .size,"at@1288"⟩) ready (by rfl)
    (by rfl) (by decide +kernel)

theorem frame_syntax : ordinarySyntaxSupported LaserFragment.fn_946 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_946,syntaxBuffers,ordinaryWrites,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append,List.append_nil]
  decide +kernel
theorem frame_scope : stmtScoped false LaserFragment.fn_946.body = true := by decide +kernel
theorem frame_return : tailReturn LaserFragment.fn_946.body = true := by decide +kernel
theorem frame_buffers : bufferUses LaserFragment.fn_946 ["toks"] = true := by
  simp only [bufferUses,LaserFragment.fn_946,syntaxBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append,List.append_nil]
  decide +kernel

theorem frame_body (interface : SameInterface q) :
    BodyRows q LaserFragment.fn_946 LaserFragment.fn_946 FramePre frameWrites [] (Sync frameWrites []) := by
  apply body_rows_of_ordinary interface
  · apply bodySupported_of_no_return_buffers
    exact returnBuffers_empty_of_direct _ (by decide +kernel)
  · intro i name member b lookup
    have named : name = "toks" := List.mem_singleton.mp (bufferUses_sound frame_buffers member)
    subst name
    obtain ⟨committed,scratch,slots,index,depth,entry,tokens,rest⟩ := i.pre
    rw [tokens.2] at lookup
    cases lookup
    exact publicRegionFor_nonconstant interface (by intro impossible; cases impossible)
  · intro i
    apply ordinarySource_of_bound_coverage frameWrites [] i frame_frozen
      (localPrefixBound_of_oldActivation _ _ i (frame_old i.entries.frozenReady))
    apply boundedOrdinarySource_of_syntax i frame_syntax frame_scope frame_return (frame_old i.entries.frozenReady)
    · intro name member b lookup
      have named : name = "toks" := List.mem_singleton.mp (bufferUses_sound frame_buffers member)
      subst name
      obtain ⟨committed,scratch,slots,index,depth,entry,tokens,rest⟩ := i.pre
      rw [tokens.2] at lookup
      cases lookup
      constructor <;> simp
    · obtain ⟨committed,scratch,slots,index,depth,entry,tokens,rest⟩ := i.pre
      exact usedAuthority_of_context tokens.1

theorem frame_refines (interface : SameInterface q) : frameRow.Refines q :=
  refines_of_no_calls q _ _ _ _ frame_frozen (frame_body interface)
    frame_syntax frame_scope frame_return
    (fun i => frame_old i.entries.frozenReady) (by decide +kernel)

#print axioms punct_refines
#print axioms threshold_refines
#print axioms frame_refines

end S4Shape.Callee.LiteWire
