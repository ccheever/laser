import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R0
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R1
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R10
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R2
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R3
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R4
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R5
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R6
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R7
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R8
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC0R9
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R0
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R1
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R10
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R2
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R3
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R4
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R5
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R6
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R7
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R8
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC1R9
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R0
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R1
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R10
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R2
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R3
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R4
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R5
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R6
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R7
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R8
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC2R9
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R0
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R1
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R10
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R2
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R3
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R4
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R5
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R6
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R7
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R8
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC3R9
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostC4R0
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostCode

/-!
[inferred] Exhaustive count and byte partition for color acceptance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite color success/refusal join.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

theorem color_post_total (a : EntryInput) (snapshot : Mem) (begin next finish count : Nat)
    (relation : next = begin+count+1) (bound : next ≤ finish) (limit : finish ≤ a.n)
    (maxInput : a.n ≤ 16777214) :
    ∃ env flow, Symbolic.execControl (colorAtAtom a snapshot) LaserFragment.fn_934.locals routeKeep Symbolic.noLengths
      (colorPostInput begin next finish) colorPost = .ok (env,flow) ∧
      ((flow = .normal ∧ Symbolic.read env "kind@1773" = .ok (u32 5)) ∨ flow = .returned [u32 7]) := by
  have byteBound : byteAt a snapshot next < 256 := (snapshot _).isLt
  by_cases c0 : count = 3
  ·
    by_cases r0 : byteAt a snapshot next ≤ 44
    ·
      refine ⟨_,_,color_post_C0R0 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r1 : byteAt a snapshot next ≤ 45
    ·
      refine ⟨_,_,color_post_C0R1 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r2 : byteAt a snapshot next ≤ 47
    ·
      refine ⟨_,_,color_post_C0R2 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r3 : byteAt a snapshot next ≤ 57
    ·
      refine ⟨_,_,color_post_C0R3 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r4 : byteAt a snapshot next ≤ 64
    ·
      refine ⟨_,_,color_post_C0R4 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r5 : byteAt a snapshot next ≤ 90
    ·
      refine ⟨_,_,color_post_C0R5 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r6 : byteAt a snapshot next ≤ 94
    ·
      refine ⟨_,_,color_post_C0R6 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r7 : byteAt a snapshot next ≤ 95
    ·
      refine ⟨_,_,color_post_C0R7 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r8 : byteAt a snapshot next ≤ 96
    ·
      refine ⟨_,_,color_post_C0R8 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r9 : byteAt a snapshot next ≤ 122
    ·
      refine ⟨_,_,color_post_C0R9 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
      exact Or.inr rfl
    refine ⟨_,_,color_post_C0R10 a snapshot begin next finish count relation bound limit maxInput byteBound c0 (by omega),?_⟩
    exact Or.inl ⟨rfl,rfl⟩
  by_cases c1 : count = 4
  ·
    by_cases r0 : byteAt a snapshot next ≤ 44
    ·
      refine ⟨_,_,color_post_C1R0 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r1 : byteAt a snapshot next ≤ 45
    ·
      refine ⟨_,_,color_post_C1R1 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r2 : byteAt a snapshot next ≤ 47
    ·
      refine ⟨_,_,color_post_C1R2 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r3 : byteAt a snapshot next ≤ 57
    ·
      refine ⟨_,_,color_post_C1R3 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r4 : byteAt a snapshot next ≤ 64
    ·
      refine ⟨_,_,color_post_C1R4 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r5 : byteAt a snapshot next ≤ 90
    ·
      refine ⟨_,_,color_post_C1R5 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r6 : byteAt a snapshot next ≤ 94
    ·
      refine ⟨_,_,color_post_C1R6 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r7 : byteAt a snapshot next ≤ 95
    ·
      refine ⟨_,_,color_post_C1R7 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r8 : byteAt a snapshot next ≤ 96
    ·
      refine ⟨_,_,color_post_C1R8 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r9 : byteAt a snapshot next ≤ 122
    ·
      refine ⟨_,_,color_post_C1R9 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
      exact Or.inr rfl
    refine ⟨_,_,color_post_C1R10 a snapshot begin next finish count relation bound limit maxInput byteBound c1 (by omega),?_⟩
    exact Or.inl ⟨rfl,rfl⟩
  by_cases c2 : count = 6
  ·
    by_cases r0 : byteAt a snapshot next ≤ 44
    ·
      refine ⟨_,_,color_post_C2R0 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r1 : byteAt a snapshot next ≤ 45
    ·
      refine ⟨_,_,color_post_C2R1 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r2 : byteAt a snapshot next ≤ 47
    ·
      refine ⟨_,_,color_post_C2R2 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r3 : byteAt a snapshot next ≤ 57
    ·
      refine ⟨_,_,color_post_C2R3 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r4 : byteAt a snapshot next ≤ 64
    ·
      refine ⟨_,_,color_post_C2R4 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r5 : byteAt a snapshot next ≤ 90
    ·
      refine ⟨_,_,color_post_C2R5 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r6 : byteAt a snapshot next ≤ 94
    ·
      refine ⟨_,_,color_post_C2R6 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r7 : byteAt a snapshot next ≤ 95
    ·
      refine ⟨_,_,color_post_C2R7 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r8 : byteAt a snapshot next ≤ 96
    ·
      refine ⟨_,_,color_post_C2R8 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r9 : byteAt a snapshot next ≤ 122
    ·
      refine ⟨_,_,color_post_C2R9 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
      exact Or.inr rfl
    refine ⟨_,_,color_post_C2R10 a snapshot begin next finish count relation bound limit maxInput byteBound c2 (by omega),?_⟩
    exact Or.inl ⟨rfl,rfl⟩
  by_cases c3 : count = 8
  ·
    by_cases r0 : byteAt a snapshot next ≤ 44
    ·
      refine ⟨_,_,color_post_C3R0 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r1 : byteAt a snapshot next ≤ 45
    ·
      refine ⟨_,_,color_post_C3R1 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r2 : byteAt a snapshot next ≤ 47
    ·
      refine ⟨_,_,color_post_C3R2 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r3 : byteAt a snapshot next ≤ 57
    ·
      refine ⟨_,_,color_post_C3R3 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r4 : byteAt a snapshot next ≤ 64
    ·
      refine ⟨_,_,color_post_C3R4 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r5 : byteAt a snapshot next ≤ 90
    ·
      refine ⟨_,_,color_post_C3R5 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r6 : byteAt a snapshot next ≤ 94
    ·
      refine ⟨_,_,color_post_C3R6 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r7 : byteAt a snapshot next ≤ 95
    ·
      refine ⟨_,_,color_post_C3R7 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inr rfl
    by_cases r8 : byteAt a snapshot next ≤ 96
    ·
      refine ⟨_,_,color_post_C3R8 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inl ⟨rfl,rfl⟩
    by_cases r9 : byteAt a snapshot next ≤ 122
    ·
      refine ⟨_,_,color_post_C3R9 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
      exact Or.inr rfl
    refine ⟨_,_,color_post_C3R10 a snapshot begin next finish count relation bound limit maxInput byteBound c3 (by omega),?_⟩
    exact Or.inl ⟨rfl,rfl⟩
  refine ⟨_,_,color_post_C4R0 a snapshot begin next finish count relation bound limit maxInput byteBound ⟨c0,c1,c2,c3⟩,Or.inr rfl⟩

#print axioms color_post_total
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
