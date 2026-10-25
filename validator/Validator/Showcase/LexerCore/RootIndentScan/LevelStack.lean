import Validator.Showcase.LexerCore.RootIndentScan.LevelMemory
import Validator.Showcase.LexerCore.RootIndentScan.StackArithmetic

/-!
[inferred] Derive the frozen push index guard before any store, then establish
the complete charged stack after the two real field writes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — charge a new slot to leading indentation bytes.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

 theorem push_slot_bound (a : EntryInput) (c : Config) (addr : Addr) (count base pos : Nat)
    (stack : IndentStack a c addr count base) (maxInput : a.n ≤ 16777214)
    (basePos : base ≤ pos) (posBound : pos ≤ a.n)
    (larger : levelIndent c addr (count-1) < pos-base) : count < 5793 := by
  have leading := push_leading stack larger
  have triangular := triangular_succ count stack.1
  have charge := stack.2.2.2.2.2.2.2
  have slots := push_count_bound a count pos maxInput posBound (by omega)
  omega

 theorem put_level_prefix (a : EntryInput) (c : Config) (count indent : Nat) (attributes : Bool) (site : Site)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (inside : count < 5793)
    (oldPrefix : LevelPrefix c a.scratch count) :
    LevelPrefix {c with state := putLevel a c.state count indent attributes site} a.scratch (count+1) := by
  have effect := put_level_bytes a c.state count indent attributes site nowrap inside
  intro i bound
  by_cases old : i < count
  · intro j hj
    exact effect.2.1 _ (oldPrefix i old j hj)
  · have eq : i = count := by omega
    subst i
    exact put_level_initialized a c.state count indent attributes site nowrap inside

 theorem put_level_stack (a : EntryInput) (c : Config) (count base pos : Nat) (site : Site)
    (stack : IndentStack a c a.scratch count base) (maxInput : a.n ≤ 16777214)
    (basePos : base ≤ pos) (posBound : pos ≤ a.n)
    (larger : levelIndent c a.scratch (count-1) < pos-base)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) :
    IndentStack a {c with state := putLevel a c.state count (pos-base) true site}
      a.scratch (count+1) pos := by
  have inside := push_slot_bound a c a.scratch count base pos stack maxInput basePos posBound larger
  apply stack_push a c _ a.scratch count base pos stack maxInput basePos posBound larger
  · exact put_level_prefix a c count (pos-base) true site nowrap inside stack.2.2.2.1
  · intro i bound
    exact put_level_read a c count i (pos-base) true site nowrap inside (by omega) (by omega)

#print axioms push_slot_bound
#print axioms put_level_prefix
#print axioms put_level_stack
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
