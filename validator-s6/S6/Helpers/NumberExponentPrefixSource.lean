import S6.Helpers.NumberTailSource

-- @ref LLP 0002.003.001#8-the-s6-pilot — the optional exponent sign is read and bound at the actual source context.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open ScopedReplay
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {loans : List String} [ClearLoans loans]
variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {begin finish : Nat} {s : Mantissa}

def exponentPrefixContext (a : EntryInput) (mem : Mem) (ctx : Surface.Context) (s : Mantissa) : Surface.Context :=
  let first := (ctx.set "pos" (Val.nat .size (s.pos+1))).set "negative" (.bool (numberNegative a mem (s.pos+1)))
  if byteAt a mem (s.pos+1)=43 ∨ byteAt a mem (s.pos+1)=45 then first.set "pos" (Val.nat .size (s.pos+2)) else first

theorem exponent_prefix_path (h : SourceData a ir ctx begin finish) (reads : MantissaBindings ctx s) (firstGap : s.pos+1<finish) :
    TemplateReplay (writes := exponentWrites) (loans := loans) fullLayouts fullProgram exponentPrefix ctx .normal
      (exponentPrefixContext a ir.state.mem ctx s) := by
  have hn : a.n≤16777214 := h.source.1.1.1
  have hf:=h.bounds.2
  let first := ctx.set "pos" (Val.nat .size (s.pos+1))
  have firstData : SourceData a ir first begin finish := h.set_aux "pos" _ (by decide) (by decide) (by decide) (by decide)
  have firstRead : first.read "pos" = .ok (Val.nat .size (s.pos+1)) := by simp [first,Val.nat]
  have byte := source_index (loans := loans) firstData (s.pos+1) (by omega)
    (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) firstRead)
  have negativeValue : PureValue (loans := loans) fullLayouts fullProgram first
      (.binary .eq (.index "b" (.var "pos")) (.num .u8 45)) (.bool (numberNegative a ir.state.mem (s.pos+1))) := by
    have raw := pure_nat_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) byte
      (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 45) (by decide)) (ir.state.mem _).isLt (by decide)
    exact raw.trans (by by_cases eq : byteAt a ir.state.mem (s.pos+1)=45 <;> simp [numberNegative,eq])
  apply TemplateReplay.add_local (loans := loans) (writes := exponentWrites) reads.pos
    (by change s.pos<2^64;omega) (by decide) (by decide) (by change s.pos+1≤9007199254740991;omega) _ (by decide)
  apply TemplateReplay.binding negativeValue
  let second := first.set "negative" (.bool (numberNegative a ir.state.mem (s.pos+1)))
  have secondData : SourceData a ir second begin finish := firstData.set_aux "negative" _ (by decide) (by decide) (by decide) (by decide)
  have secondRead : second.read "pos" = .ok (Val.nat .size (s.pos+1)) := by simpa [second] using firstRead
  have secondByte := source_index (loans := loans) secondData (s.pos+1) (by omega)
    (PureValue.var (loans := loans) (layouts := fullLayouts) (p := fullProgram) secondRead)
  have signTest : PureValue (loans := loans) fullLayouts fullProgram second
      (.binary .orElse (.binary .eq (.index "b" (.var "pos")) (.num .u8 43)) (.binary .eq (.index "b" (.var "pos")) (.num .u8 45)))
      (.bool (decide (byteAt a ir.state.mem (s.pos+1)=43 ∨ byteAt a ir.state.mem (s.pos+1)=45))) := by
    have raw := pure_orElse (loans := loans) (ls := fullLayouts) (p := fullProgram)
      (pure_nat_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) secondByte
        (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 43) (by decide)) (ir.state.mem _).isLt (by decide))
      (pure_nat_eq (loans := loans) (ls := fullLayouts) (p := fullProgram) secondByte
        (PureValue.num (loans := loans) (layouts := fullLayouts) (p := fullProgram) (n := 45) (by decide)) (ir.state.mem _).isLt (by decide))
    exact raw.trans (by by_cases plus : byteAt a ir.state.mem (s.pos+1)=43 <;>
      by_cases minus : byteAt a ir.state.mem (s.pos+1)=45 <;> simp [plus,minus])
  apply TemplateReplay.branch signTest
  by_cases sign : byteAt a ir.state.mem (s.pos+1)=43 ∨ byteAt a ir.state.mem (s.pos+1)=45
  · simp only [sign,decide_true,ite_true,List.append_eq,List.cons_append,List.nil_append]
    have increment := TemplateReplay.add_local (loans := loans) (writes := exponentWrites) (layouts := fullLayouts) (p := fullProgram) (k := .size) (x := s.pos+1) (y := 1)
      secondRead (by change s.pos+1<2^64;omega) (by decide) (by decide) (by change s.pos+1+1≤9007199254740991;omega)
      (TemplateReplay.nil (loans := loans) (writes := exponentWrites)) (by decide)
    simpa only [exponentPrefixContext,sign,ite_true,show s.pos+1+1=s.pos+2 by omega] using increment
  · simp only [sign,decide_false,Bool.false_eq_true,ite_false,List.append_eq,List.nil_append]
    simpa only [exponentPrefixContext,sign,ite_false] using
      (TemplateReplay.nil (loans := loans) (writes := exponentWrites) (layouts := fullLayouts) (p := fullProgram) (c := second))

theorem exponent_prefix_heap : (exponentPrefixContext a mem ctx s).heap=ctx.heap := by
  by_cases sign : byteAt a mem (s.pos+1)=43 ∨ byteAt a mem (s.pos+1)=45 <;> simp [exponentPrefixContext,sign,Surface.Context.set]

theorem exponent_prefix_data (h : SourceData a ir ctx begin finish) :
    SourceData a ir (exponentPrefixContext a ir.state.mem ctx s) begin finish := by
  apply h.same_heap _ _ _ exponent_prefix_heap
  all_goals by_cases sign : byteAt a ir.state.mem (s.pos+1)=43 ∨ byteAt a ir.state.mem (s.pos+1)=45 <;> simp [exponentPrefixContext,sign]

theorem exponent_prefix_bindings (reads : MantissaBindings ctx s) (expRead : ctx.read "exponent" = .ok (signedVal 0)) :
    ExponentBindings (exponentPrefixContext a mem ctx s) s (numberNegative a mem (s.pos+1)) (numberAfterSign a mem (s.pos+1)) 0 := by
  by_cases sign : byteAt a mem (s.pos+1)=43 ∨ byteAt a mem (s.pos+1)=45
  all_goals
    constructor
    · constructor <;> simp [exponentPrefixContext,numberAfterSign,sign,Val.nat,signedVal,
        reads.pos,reads.digits,reads.zeros,reads.significant,reads.fraction,reads.comparison,Nat.add_assoc]
    · simp [exponentPrefixContext,sign,expRead]
    · simp [exponentPrefixContext,sign,read_set_boolean]

#print axioms exponent_prefix_path
#print axioms exponent_prefix_heap
#print axioms exponent_prefix_data
#print axioms exponent_prefix_bindings
end S6.Pilot.NumberJoint
