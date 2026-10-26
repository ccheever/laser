import S4Shape.Callee.Frozen
import S4Shape.Callee.Vendor

-- @ref LLP 0002.003#118-s4-the-route — name the exact remaining unchanged helper rows at S3's existing call-site preconditions.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def PunctPre (_ : EntryInput) (c : Config) : Prop :=
  ∃ first next : BitVec 8, Entry LaserFragment.fn_951 c c ∧
    Inputs c [("c@5734",.bits .w8 first),("next@5741",.bits .w8 next)]

def NumberPre (a : EntryInput) (c : Config) : Prop :=
  ∃ begin finish : Nat, Entry LaserFragment.fn_938 c c ∧ Source a c ∧ Pool a c ∧
    NumberSlice a c.state.mem begin finish ∧
    Inputs c [("begin@4894",u64 begin),("end@4907",u64 finish)]

def TemplatePre (a : EntryInput) (c : Config) : Prop :=
  ∃ start limit committed scratch slots : Nat, Entry LaserFragment.fn_947 c c ∧ Source a c ∧ Tokens a c ∧
    start < limit ∧ limit ≤ a.n ∧ limit+1 ≤ a.n+64 ∧
    TemplateTail a committed scratch slots ∧ limit-start ≤ slots ∧ TokenPrefix a c committed ∧
    Inputs c [("start@1450",u64 start),("limit@1463",u64 limit),("scratch@1476",u64 scratch)]

def templateWrites (a : EntryInput) (c : Config) : Addr → Prop :=
  TokenRange a (localNat c "scratch@1476") (localNat c "limit@1463" - localNat c "start@1450")

def TrimmedPre (a : EntryInput) (c : Config) : Prop :=
  ∃ begin finish : Nat, Entry LaserFragment.fn_950 c c ∧ Source a c ∧
    begin ≤ finish ∧ finish ≤ a.n ∧ Inputs c [("begin@4967",u64 begin),("finish@4980",u64 finish)]

def DeclarationPre (a : EntryInput) (c : Config) : Prop :=
  ∃ start limit : Nat, Entry LaserFragment.fn_948 c c ∧ Source a c ∧
    start ≤ limit ∧ limit ≤ a.n ∧ Inputs c [("start@2849",u64 start),("limit@2862",u64 limit)]

def punctRow : Row := ⟨LaserFragment.fn_951,LaserFragment.fn_951,PunctPre,(fun _ _ _ => False),[]⟩
def numberRow : Row := ⟨LaserFragment.fn_938,LaserFragment.fn_938,NumberPre,(fun _ _ _ => False),[]⟩
def templateRow : Row := ⟨LaserFragment.fn_947,LaserFragment.fn_947,TemplatePre,templateWrites,[]⟩
def trimmedRow : Row := ⟨LaserFragment.fn_950,LaserFragment.fn_950,TrimmedPre,(fun _ _ _ => False),[]⟩
def declarationRow : Row := ⟨LaserFragment.fn_948,LaserFragment.fn_948,DeclarationPre,(fun _ _ _ => False),[]⟩

structure OtherScanRows (q : Program) : Prop where
  punct : punctRow.Refines q
  number : numberRow.Refines q
  template : templateRow.Refines q

structure OtherRootRows (q : Program) : Prop where
  trimmed : trimmedRow.Refines q
  declaration : declarationRow.Refines q

/-- Only the frozen halves; these are existing S3 summaries, not new helper
semantics. The corresponding two-program helper rows above remain open. -/
theorem punct_frozen : FrozenReturns punctRow.frozen punctRow.pre punctRow.writes punctRow.mutable := by
  intro a c pre
  obtain ⟨first,next,entry,inputs⟩ := pre
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    (helper_summaries a).punct c first next LaserFragment.fn_951 (by rfl) c
      ⟨entry.2.1,entry,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned => exact ⟨⟨vs,t,n,segment,safe,immutable,post.2.2.2.1⟩⟩

theorem number_frozen : FrozenReturns numberRow.frozen numberRow.pre numberRow.writes numberRow.mutable := by
  intro a c pre
  obtain ⟨begin,finish,entry,source,pool,slice,inputs⟩ := pre
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    (helper_summaries a).number_overflows c begin finish LaserFragment.fn_938 (by rfl) c
      ⟨entry.2.1,entry,source,pool,slice,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned => exact ⟨⟨vs,t,n,segment,safe,immutable,post.2.2⟩⟩

theorem trimmed_frozen : FrozenReturns trimmedRow.frozen trimmedRow.pre trimmedRow.writes trimmedRow.mutable := by
  intro a c pre
  obtain ⟨begin,finish,entry,source,lower,upper,inputs⟩ := pre
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    (helper_summaries a).trimmed_end c begin finish LaserFragment.fn_950 (by rfl) c
      ⟨entry.2.1,entry,source,lower,upper,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned => exact ⟨⟨vs,t,n,segment,safe,immutable,post.2⟩⟩

theorem declaration_frozen : FrozenReturns declarationRow.frozen declarationRow.pre
    declarationRow.writes declarationRow.mutable := by
  intro a c pre
  obtain ⟨start,limit,entry,source,lower,upper,inputs⟩ := pre
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    (helper_summaries a).declaration c start limit LaserFragment.fn_948 (by rfl) c
      ⟨entry.2.1,entry,source,lower,upper,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned => exact ⟨⟨vs,t,n,segment,safe,immutable,post.2⟩⟩

theorem template_frozen : FrozenReturns templateRow.frozen templateRow.pre templateRow.writes
    templateRow.mutable := by
  intro a c pre
  obtain ⟨start,limit,committed,scratch,slots,entry,source,tokens,lower,upper,padding,
    tail,room,prefix_,inputs⟩ := pre
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ :=
    (helper_summaries a).template_end c start limit committed scratch slots LaserFragment.fn_947 (by rfl) c
      ⟨entry.2.1,entry,source,tokens,lower,upper,padding,tail,room,prefix_,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    have inputBound : a.n ≤ 16777214 := source.1.1.1
    have startValue : localNat c "start@1450" = start := by
      have read := inputs ("start@1450",u64 start) (by simp)
      simp only [localNat,read,u64]
      exact Nat.mod_eq_of_lt (by omega)
    have limitValue : localNat c "limit@1463" = limit := by
      have read := inputs ("limit@1463",u64 limit) (by simp)
      simp only [localNat,read,u64]
      exact Nat.mod_eq_of_lt (by omega)
    have scratchValue : localNat c "scratch@1476" = scratch := by
      have read := inputs ("scratch@1476",u64 scratch) (by simp)
      simp only [localNat,read,u64]
      have capacity := tail.2.2
      have storage := tail.2.1
      exact Nat.mod_eq_of_lt (by omega)
    refine ⟨⟨vs,t,n,segment,safe,immutable,?_⟩⟩
    simpa only [templateRow,templateWrites,startValue,limitValue,scratchValue] using post.2.1

#print axioms punct_frozen
#print axioms number_frozen
#print axioms trimmed_frozen
#print axioms declaration_frozen
#print axioms template_frozen
end S4Shape.Callee
