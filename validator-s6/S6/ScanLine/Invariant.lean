import S6.ScanLine.CommitJoint

/-!
[inferred] The inherited S3 resource invariant is transported through common
read/allocate prefixes, retaining the actual diagnostic cell explicitly.
-- @ref LLP 0002.003.001#8-the-s6-pilot — common loop/resource bookkeeping.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {c t : Config} {initial current : LexState} {start finish cursor available : Nat}

theorem invariant_inputs (inv : ScanInvariant a c initial current start finish cursor available) :
    Inputs c (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1

theorem invariant_of_alloc (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame=c.frame) (effect : AllocReadEffect keep c.frame c.state t.state)
    (kept : ∀ name ∈ Scan.scanKeep, name ∈ keep) :
    ScanInvariant a t initial current start finish cursor available := by
  obtain ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,nref,line,base,seen,depth,ntok,
    input,⟨bad,badInput,badLower,badUpper⟩,prefix_,credit,room,tail⟩ := inv
  have inputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    intro pair member
    rw [frame,effect.params pair.1 (kept _ ?_)]
    · exact input pair member
    · simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl <;> simp [Scan.scanKeep,Scan.scanReadonly]
  have afterBad : Inputs t [("bad_col@1360",u32 bad)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [frame,effect.params "bad_col@1360" (kept _ (by simp [Scan.scanKeep,Scan.scanReadonly]))]
    exact badInput ("bad_col@1360",u32 bad) (by simp)
  exact ⟨source_of_same_bytes src frame effect.memory effect.initialized,
    tokens_of_same_bytes tokens frame effect.memory effect.initialized,
    pool_of_same_bytes pool frame effect.memory effect.initialized,bounded,ordered,cursorBound,finishBound,nref,line,base,seen,depth,ntok,
    inputs,⟨bad,afterBad,badLower,badUpper⟩,tokenPrefix_of_same_bytes prefix_ effect.memory effect.initialized,credit,room,tail⟩

theorem invariant_new_bad (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame=c.frame) (effect : CoreRules.LocalEffect c.frame keep c.state t.state)
    (kept : ∀ name ∈ Scan.scanKeep, name ≠ "bad_col@1360" → name ∈ keep)
    (badInput : Inputs t [("bad_col@1360",u32 bad)]) (lower : 1 ≤ bad) (upper : bad ≤ finish-initial.base+1) :
    ScanInvariant a t initial current start finish cursor available := by
  obtain ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,nref,line,base,seen,depth,ntok,
    input,oldBad,prefix_,credit,room,tail⟩ := inv
  have inputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    intro pair member
    rw [frame,effect.2.2.2.2.2 pair.1 (kept _ ?_ ?_)]
    · exact input pair member
    all_goals
      simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl
      all_goals first | simp [Scan.scanKeep,Scan.scanReadonly] | decide
  exact ⟨source_of_same_bytes src frame effect.2.1 effect.2.2.1,
    tokens_of_same_bytes tokens frame effect.2.1 effect.2.2.1,
    pool_of_same_bytes pool frame effect.2.1 effect.2.2.1,bounded,ordered,cursorBound,finishBound,nref,line,base,seen,depth,ntok,
    inputs,⟨bad,badInput,lower,upper⟩,tokenPrefix_of_same_bytes prefix_ effect.2.1 effect.2.2.1,credit,room,tail⟩

#print axioms invariant_of_alloc
#print axioms invariant_new_bad
end S6.ScanLine
