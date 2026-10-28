import S6.LexSpans.Parameters
import Validator.Showcase.LexerCore.RootPhysical.PhysicalSearch
import S6.ScanLine.Arithmetic
import S6.ScanLine.LoopValues

/-!
[inferred] Source annotations/test/increment for the physical-line cursor,
including padded initialized byte reads and all inherited permissions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — pair the physical-line loop's exact source constructs.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def physicalCondition : Surface.Expr :=
  .binary .andThen (.binary .lt (.var "physical_end") (.var "n"))
    (.binary .ne (.index "b" (.var "physical_end")) (.num .u8 10))
def physicalInvariants : List Surface.Expr :=
  [.binary .andThen (.binary .le (.var "physical_end") (.var "n")) (.binary .le (.var "n") (.len "b"))]
def physicalRank : Surface.Expr := .binary .sub (.var "n") (.var "physical_end")
def physicalBody : List Surface.Stmt := [.addAssign (.local "physical_end") (.num .size 1)]

structure PhysicalSource (a : EntryInput) (s : Scope) (cursor : Nat) : Prop where
  params : Parameters a s
  view : SourceView a s
  read : machineRead s.context s.loans "physical_end" = .ok (Val.nat .size cursor)
  writable : (s.readonly.contains "physical_end" || s.loans.contains "physical_end") = false

theorem byte_beq_nat (byte : BitVec 8) (bound : n < 256) :
    (byte.toNat == n) = (byte == BitVec.ofNat 8 n) := by
  apply Bool.eq_iff_iff.mpr
  simp only [beq_iff_eq]
  constructor
  · intro same; exact BitVec.eq_of_toNat_eq (by simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound] using same)
  · intro same; rw [same]; exact Nat.mod_eq_of_lt bound

theorem physical_test_source (header : PhysicalSource a s cursor) (bound : cursor ≤ a.n) :
    ExprPath fullLayouts fullProgram physicalCondition s (.bool (RootPhysical.physicalTest a s.context.heap.mem cursor)) s := by
  have hn := header.view.maxInput
  have left := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .lt)
    (ExprPath.var header.read) (ExprPath.var header.params.n) rfl rfl
    (by change cursor < 2^64; omega) (by change a.n < 2^64; omega) rfl
  have right := nat_ne (header.view.index _ (ExprPath.var header.read) (by omega : cursor < a.n+64))
    (ExprPath.num (k := .u8) (n := 10) (by decide)) (BitVec.isLt _) (by decide)
  have joined := ExprPath.andThen left right
  have literal : (10 : Byte) = BitVec.ofNat 8 10 := by decide
  simpa only [physicalCondition,RootPhysical.physicalTest,byteAt,bne,literal,
    byte_beq_nat _ (by decide : 10 < 256)] using joined

theorem physical_invariants_source (header : PhysicalSource a s cursor) (bound : cursor ≤ a.n) :
    ClausesHold fullLayouts fullProgram physicalInvariants s := by
  intro clause member
  cases List.mem_singleton.mp member
  have hn := header.view.maxInput
  have left := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var header.read) (ExprPath.var header.params.n) rfl rfl
    (by change cursor < 2^64; omega) (by change a.n < 2^64; omega) rfl
  have length := ExprPath.len (layouts := fullLayouts) (p := fullProgram) header.params.source
    (by change a.n+64 ≤ 9007199254740991; omega)
  have right := ExprPath.nat_binary (op := .le) (ExprPath.var header.params.n) length rfl rfl
    (by change a.n < 2^64; omega) (by change a.n+64 < 2^64; omega) rfl
  exact ExprPath.andThen (expr_result (other := .bool true) left (by simp [bound]))
    (expr_result (other := .bool true) right (by simp [sourceBuffer,show a.n ≤ a.n+64 by omega]))

theorem physical_rank_source (header : PhysicalSource a s cursor) (bound : cursor ≤ a.n) :
    ExprPath fullLayouts fullProgram physicalRank s (Val.nat .size (a.n-cursor)) s := by
  apply size_sub (ExprPath.var header.params.n) (ExprPath.var header.read)
    (by have := header.view.maxInput; change a.n ≤ 9007199254740991; omega) bound

theorem physical_body_source (header : PhysicalSource a s cursor) (inside : cursor < a.n) :
    ScanLine.Prefix fullLayouts fullProgram physicalBody s .normal
      (put s "physical_end" (Val.nat .size (cursor+1))) := by
  exact add_local_size header.read header.writable
    (by have := header.view.maxInput; change cursor+1 ≤ 9007199254740991; omega) (by decide) ScanLine.Prefix.nil

theorem PhysicalSource.advance (header : PhysicalSource a s cursor) :
    PhysicalSource a (put s "physical_end" (Val.nat .size (cursor+1))) (cursor+1) := by
  have effect : LocalEffect ["physical_end"] s (put s "physical_end" (Val.nat .size (cursor+1))) := LocalEffect.put (by simp)
  exact ⟨header.params.local effect (by intro name member; simp [parameterNames] at member; rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp),
    header.view.put (by decide),read_put_scalar (Bool.or_eq_false_iff.mp header.writable).2,header.writable⟩

#print axioms physical_test_source
#print axioms physical_body_source
end S6.LexSpans
