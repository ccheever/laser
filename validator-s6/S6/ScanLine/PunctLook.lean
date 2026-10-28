import S6.ScanLine.VendorSource
import Validator.Showcase.LexerCore.ScanIdentPunct.PunctResult

/-!
[observed] The lookahead is the frozen source conditional and IR argument tree.
[inferred] Generic initialized-read rules check its two choices.
-- @ref LLP 0002.003.001#8-the-s6-pilot — punctuation argument correspondence.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
attribute [local simp] vendorKeep Scan.scanKeep extra

def punctLookExpr : Surface.Expr := .conditional
  (.binary .lt (.binary .add (.var "i") (.num .size 1)) (.var "end"))
  (.index "b" (.binary .add (.var "i") (.num .size 1))) (.num .u8 0)

def punctNext (a : EntryInput) (memory : Mem) (cursor finish : Nat) : BitVec 8 :=
  if cursor+1 < finish then memory (a.source+BitVec.ofNat 64 (cursor+1)) else 0

theorem punct_look_source (header : CursorScope a s cursor finish) (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram punctLookExpr s
      (Val.nat .u8 (punctNext a s.context.heap.mem cursor finish).toNat) s := by
  have hn := header.view.maxInput
  have next := size_add (layouts := fullLayouts) (p := fullProgram) (ExprPath.var header.cursor) (ExprPath.num (k := .size) (n := 1) (by decide)) (by change cursor+1 ≤ 9007199254740991; omega)
  have test := size_lt next (ExprPath.var header.limit) (by omega) (by omega)
  apply ExprPath.conditional test
  by_cases inside : cursor+1 < finish
  · simpa only [inside,decide_true,ite_true,punctNext,byteAt] using
      (header.view.index _ next (by omega))
  · simpa only [inside,decide_false,Bool.false_eq_true,ite_false,punctNext,show (0 : BitVec 8).toNat = 0 from rfl] using
      (ExprPath.num (layouts := fullLayouts) (p := fullProgram) (s := s) (k := .u8) (n := 0) (by decide))

theorem punct_arguments_certificate (a : EntryInput) (memory : Mem) (cursor finish : Nat) (byte : BitVec 8)
    (hn : a.n ≤ 16777214) (ordered : cursor ≤ finish) (bound : finish ≤ a.n) :
    ∃ env, Hoare.Symbolic.execControl
      (Hoare.Symbolic.controlReadAtom scanLineFn.locals vendorKeep (Scan.sourceLengths a)
        (Hoare.Symbolic.byteFetch "b" a.source (a.n+64) memory)) scanLineFn.locals vendorKeep
      (Scan.sourceLengths a) [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("end@1289",u64 finish)] punctArguments = .ok (env,.normal) ∧
      Hoare.Symbolic.read env "$callArgument366" = .ok (.bits .w8 byte) ∧
      Hoare.Symbolic.read env "$callArgument376" = .ok (.bits .w8 (punctNext a memory cursor finish)) := by
  have nextBound : cursor+1 < a.n+64 := by omega
  have safe := CoreRules.safe_size_add cursor 1 (by omega)
  by_cases inside : cursor+1 < finish
  all_goals refine ⟨_,(by number_cert),?_,?_⟩
  all_goals simp [*,punctNext,Hoare.Symbolic.read,List.find?,Option.toExcept,u64]

#print axioms punct_arguments_certificate
end S6.ScanLine
