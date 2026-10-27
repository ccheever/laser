import S6.Joint
import Validator.Showcase.LexerLeaf.Simple.Digit
import Validator.Showcase.LexerLeaf.Simple.Hex
import Validator.Showcase.LexerLeaf.Simple.Space
import Validator.Showcase.LexerLeaf.Simple.Word

-- @ref LLP 0002.003.001#8-the-s6-pilot — scalar helpers at the actual Scope and arbitrary IR callers.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- One packaging proof for the common S3 scalar contract. -/
theorem scalar_normal {fn : Validator.Showcase.FragmentV1.Function} {surface : Surface.Function}
    (result : surface.result = some .bool)
    (noInouts : ∀ param ∈ fn.params, ∀ names, param ≠ .inout names)
    (lookup : lexerS3.function fn.name = .ok fn)
    (summary : ∀ a, scalarContract a fn irName meaning)
    (path : ∀ scope (byte : BitVec 8),
      machineRead scope.context scope.loans "c" = .ok (Val.nat .u8 byte.toNat) →
      BodyPath fullLayouts fullProgram surface.body scope (.returned (.bool (meaning byte.toNat))) scope) :
    Joint.Normal fn surface (Joint.Entry.scalar irName) := by
  intro a c entry ready contract
  obtain ⟨byte,inputs,read,mem,initialized⟩ := contract
  obtain ⟨exit_,values,t,count,segment,post,safe,immutable⟩ :=
    summary a c byte fn lookup c ⟨ready.1,⟨rfl,ready⟩,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  obtain ⟨rfl,effect,_⟩ := post
  refine ⟨[.bool (meaning byte.toNat)],t,.bool (meaning byte.toNat),entry,
    ⟨count,segment,safe,immutable⟩,effect.1,effect.2.1,?_,?_,rfl,?_,?_,?_⟩
  · simpa only [Joint.bodyFlow,result] using path entry byte read
  · simp [result]
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans mem
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans initialized
  · intro param member names equal
    exact False.elim (noInouts param member names equal)

theorem digit_normal : Joint.Normal LaserFragment.fn_940 digit Joint.Entry.digit := by
  apply scalar_normal rfl (by simp [LaserFragment.fn_940]) rfl Simple.digit
  intro scope byte read
  exact BodyPath.result (digit_expression_path byte.isLt read)

theorem word_normal : Joint.Normal LaserFragment.fn_943 word Joint.Entry.word := by
  apply scalar_normal rfl (by simp [LaserFragment.fn_943]) rfl Simple.word
  intro scope byte read
  exact BodyPath.result (word_expression_path (by rfl) (by rfl) byte.isLt read)

theorem space_expression_path (scope : Scope) (byte : BitVec 8)
    (read : machineRead scope.context scope.loans "c" = .ok (Val.nat .u8 byte.toNat)) :
    BodyPath fullLayouts fullProgram spaceFn.body scope (.returned (.bool (spaceByte byte.toNat))) scope := by
  apply BodyPath.result
  exact ExprPath.orElse
    (ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (n := 32) (by decide)) rfl rfl byte.isLt (by decide) rfl)
    (ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (n := 9) (by decide)) rfl rfl byte.isLt (by decide) rfl)

theorem space_normal : Joint.Normal LaserFragment.fn_942 spaceFn Joint.Entry.space :=
  scalar_normal rfl (by simp [LaserFragment.fn_942]) rfl Simple.space space_expression_path

theorem hex_expression_path (scope : Scope) (byte : BitVec 8)
    (read : machineRead scope.context scope.loans "c" = .ok (Val.nat .u8 byte.toNat)) :
    BodyPath fullLayouts fullProgram hexFn.body scope (.returned (.bool (hexByte byte.toNat))) scope := by
  apply BodyPath.result
  exact ExprPath.orElse
    (ExprPath.orElse (digit_call_path (by rfl) byte.isLt (ExprPath.var read))
      (ExprPath.andThen
        (ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (n := 65) (by decide)) rfl rfl byte.isLt (by decide) rfl)
        (ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (n := 70) (by decide)) rfl rfl byte.isLt (by decide) rfl)))
    (ExprPath.andThen
      (ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (n := 97) (by decide)) rfl rfl byte.isLt (by decide) rfl)
      (ExprPath.nat_binary (ExprPath.var read) (ExprPath.num (n := 102) (by decide)) rfl rfl byte.isLt (by decide) rfl))

theorem hex_normal : Joint.Normal LaserFragment.fn_941 hexFn Joint.Entry.hex :=
  scalar_normal rfl (by simp [LaserFragment.fn_941]) rfl Simple.hex hex_expression_path

#print axioms scalar_normal
#print axioms digit_normal
#print axioms word_normal
#print axioms space_expression_path
#print axioms space_normal
#print axioms hex_expression_path
#print axioms hex_normal
end S6.Pilot
