import Validator.Showcase.LexerCore.ScanIdentPunct.Route

/-!
[inferred] Join a route's actual cursor/kind/depth assignments to the frozen
commit precondition. Source/pool/token resources follow from local-only effects.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish the explicit candidate callback.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def postRO : List Name := (scanReadonly.filter (· != "s@1319.depth")) ++ extra

theorem protects_post : ∀ n ∈ keep, n ∈ postRO := by
  intro n hn
  simp [keep,scanReadonly] at hn
  rcases hn with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [postRO,extra,scanReadonly]

theorem candidate_local (a : EntryInput) (c t : Config) (initial current : LexState)
    (start finish cursor next available kind depth : Nat) (byte : BitVec 8)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (flags : ScanFlags initial current) (bounds : initial.depth ≤ start ∧ initial.base ≤ start)
    (live : LiveFrame LaserFragment.fn_934 t) (frame : t.frame = c.frame)
    (effect : LocalEffect c.frame postRO c.state t.state)
    (carried : Inputs c (carry byte cursor finish (cursor-initial.base+1)))
    (reads : Inputs t [("i@1393",u64 next),("kind@1773",u32 kind),("s@1319.depth",u64 depth)])
    (advance : cursor < next) (nextBound : next ≤ finish) (kindBound : kind ≤ 41)
    (depthBound : depth ≤ current.depth+1) :
    Candidate a c t initial current start finish cursor next available kind depth := by
  have oldInputs := inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1
  have stateInputs : Inputs t (({ current with depth := depth } : LexState).values "s@1319") := by
    intro nv hm
    simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals first
      | exact reads ("s@1319.depth",u64 depth) (by simp)
      | (rw [frame,effect.2.2.2.2.2 _ (by simp [postRO,extra,scanReadonly])]
         exact oldInputs _ (by simp [LexState.values]))
  have tCarry := inputs_local carried frame effect (by
    intro nv hm
    simp only [carry,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl | rfl <;> simp [postRO,extra,scanReadonly])
  refine ⟨inv,flags,bounds,live,source_of_same_bytes inv.1 frame effect.2.1 effect.2.2.1,
    tokens_of_same_bytes inv.2.1 frame effect.2.1 effect.2.2.1,
    pool_of_same_bytes inv.2.2.1 frame effect.2.1 effect.2.2.1,
    tokenPrefix_of_same_bytes inv.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 effect.2.1 effect.2.2.1,
    advance,nextBound,kindBound,depthBound,?_⟩
  intro nv hm
  simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hm
  rcases hm with hs | rfl | rfl | rfl | rfl | rfl
  · exact stateInputs nv hs
  · exact reads ("i@1393",u64 next) (by simp)
  · exact tCarry ("begin@1610",u64 cursor) (by simp [carry])
  · exact reads ("kind@1773",u32 kind) (by simp)
  · exact tCarry ("end@1289",u64 finish) (by simp [carry])
  · exact tCarry ("bad_col@1360",u32 (cursor-initial.base+1)) (by simp [carry])

#print axioms candidate_local
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
