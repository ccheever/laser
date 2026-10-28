import S6.ScanLine.CalleeResult
import S6.ScanLine.CalleeSpec
import S6.ScanLine.HeapFields

/-!
[inferred] Internal scalar test frames let an inlined predicate consume the
supplied callee joint without imposing a caller-stack condition on scan_line.
Only frame/input certificates are proved here, never a helper joint.
-- @ref LLP 0002.003.001#8-the-s6-pilot — adapt supplied scalar joints at inlined uses.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

inductive ScalarPredicate where
  | letter | digit | hex | space | word

def ScalarPredicate.ir : ScalarPredicate → Validator.Showcase.FragmentV1.Function
  | .letter => LaserFragment.fn_939 | .digit => LaserFragment.fn_940
  | .hex => LaserFragment.fn_941 | .space => LaserFragment.fn_942 | .word => LaserFragment.fn_943

def ScalarPredicate.surface : ScalarPredicate → Surface.Function
  | .letter => S6.Pilot.letter | .digit => S6.Pilot.digit
  | .hex => hexFn | .space => spaceFn | .word => S6.Pilot.word

def ScalarPredicate.argument : ScalarPredicate → String
  | .letter => "c@264" | .digit => "c@359" | .hex => "c@429"
  | .space => "c@536" | .word => "c@606"

def ScalarPredicate.meaning : ScalarPredicate → Nat → Bool
  | .letter => letterByte | .digit => digitByte | .hex => hexByte
  | .space => spaceByte | .word => wordByte

def scalarBindings (k : ScalarPredicate) : List Binding :=
  k.ir.locals.zipIdx.map fun (decl,index) => ⟨decl,index,index⟩

def scalarFixture (k : ScalarPredicate) (heap : State) (byte : BitVec 8) : Config :=
  ⟨{heap with cells := (fun i => if i = 0 then some (.bits .w8 byte) else none), nextCell := k.ir.locals.length},
    ⟨k.ir.name,scalarBindings k,[],k.ir.results⟩,[],[]⟩

theorem scalar_fixture_ready (k : ScalarPredicate) (heap : State) (byte : BitVec 8) :
    FrameReady k.ir (scalarFixture k heap byte) := by
  cases k <;>
    simp [FrameReady,scalarFixture,scalarBindings,ScalarPredicate.ir,
      LaserFragment.fn_939,LaserFragment.fn_940,LaserFragment.fn_941,
      LaserFragment.fn_942,LaserFragment.fn_943,List.zipIdx,List.pairwise_cons,
      paramNames,Frame.read,Frame.binding,Ty.accepts,BEq.beq,instBEqWidth.beq,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure] <;> omega

theorem scalar_fixture_inputs (k : ScalarPredicate) (heap : State) (byte : BitVec 8) :
    Inputs (scalarFixture k heap byte) [(k.argument,.bits .w8 byte)] := by
  intro nv member
  simp only [List.mem_singleton] at member
  subst nv
  cases k <;> rfl

#print axioms scalar_fixture_ready
end S6.ScanLine
