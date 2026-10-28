import S6.ScanLine.ResultShape.Machine
import S6.ScanLine.Syntax

-- @ref LLP 0002.003.001#8-the-s6-pilot — decode primitive refusal returns from their source syntax.
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem u32_result_value {layouts : List Layout} (code : ResultShape.BodyShape (.integer .u32) ss)
    (path : BodyPath layouts p ss s (.returned result) t)
    (values : Surface.returnValues result = .ok [u32 n]) : result = Val.nat .u32 n := by
  have shape := ResultShape.body_path code path
  cases result <;> simp only [ResultShape.Tag.holds] at shape
  all_goals try contradiction
  rename_i kind raw
  cases raw <;> simp only [ResultShape.Tag.holds] at shape
  all_goals try contradiction
  rename_i width bits
  obtain ⟨rfl,rfl⟩ := shape
  have same : (.bits IntTy.u32.width bits : Value) = u32 n := by
    simpa only [Surface.returnValues,scalarValue,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Except.ok.injEq,List.cons.injEq,and_true] using values
  exact congrArg (Val.scalar .u32) same

theorem quoted_return_shape : ResultShape.BodyShape (.integer .u32) quoted := by
  rw [quoted_shape,quote_loop_shape,quote_body_shape,quote_escape_shape]
  simp only [ResultShape.BodyShape,ResultShape.StmtShape]
  repeat' constructor

#print axioms u32_result_value
end S6.ScanLine
