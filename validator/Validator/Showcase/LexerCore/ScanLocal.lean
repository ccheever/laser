import Validator.Showcase.LexerCore.ScanPrefixCode
import Validator.Showcase.LexerCore.LiveFrame

/-!
[inferred] Finite scalar prefixes may change temporaries while keeping the
complete scan header state. The cursor is protected explicitly for these paths.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — local invariant transport between call sites.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
variable {start : Nat}

def scanKeep : List Name := scanReadonly ++ ["i@1393"]

 theorem invariant_of_local (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame = c.frame) (effect : LocalEffect c.frame scanKeep c.state t.state) :
    ScanInvariant a t initial current start finish cursor available := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,nref,line,base,
    seen,depth,ntok,inputs,⟨badCol,bad,badLower,badUpper⟩,tokPrefix,credit,room,tail⟩
  have reads (name : Name) (member : name ∈ scanKeep) : t.frame.read t.state name = c.frame.read c.state name := by
    rw [frame]
    exact effect.2.2.2.2.2 name member
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    intro nv member
    rw [reads nv.1 (by
      simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with member | member
      · rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [scanKeep,scanReadonly]
      · rcases member with rfl; simp [scanKeep])]
    exact inputs nv member
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    rw [reads "bad_col@1360" (by simp [scanKeep,scanReadonly])]
    exact bad ("bad_col@1360",u32 badCol) (by simp)
  exact ⟨source_of_same_bytes src frame effect.2.1 effect.2.2.1,
    tokens_of_same_bytes tokens frame effect.2.1 effect.2.2.1,
    pool_of_same_bytes pool frame effect.2.1 effect.2.2.1,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,⟨badCol,afterBad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes tokPrefix effect.2.1 effect.2.2.1,credit,room,tail⟩

#print axioms invariant_of_local
end Validator.Showcase.FragmentV1.Lexer.Scan
