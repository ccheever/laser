import SInline.RootPath

-- @ref LLP 0002.003#118-s4-the-route — compose actual inline prefixes across structured sequence boundaries.
namespace SInline.RootPath
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxHeartbeats 2000000
noncomputable def variant_seq (c middle t : Config) (left right : Stmt)
    (first : Checked inlineProgram a left {c with todo := .stmt right :: c.todo} .normal [] middle)
    (firstBytes : Hoare.ByteEffect allowed c.state middle.state)
    (second : RootPath.Prefix allowed {middle with todo := .stmt right :: c.todo} t) :
    RootPath.Prefix allowed {c with todo := .stmt (.seq left right) :: c.todo} t := by
  have todo : middle.todo = .stmt right :: c.todo := by cases first.segment <;> assumption
  have rest : Steps inlineProgram second.count middle t := by
    simpa only [Split.restore_todo todo] using second.path
  exact ⟨first.count+1+second.count,(Steps.cons (step_seq inlineProgram c left right) first.segment.path).trans rest,
    firstBytes.trans second.bytes⟩

def variant_seq_prefix (c middle t : Config) (left right : Stmt)
    (first : RootPath.Prefix allowed {c with todo := .stmt left :: .stmt right :: c.todo} middle)
    (todo : middle.todo = .stmt right :: c.todo)
    (second : RootPath.Prefix allowed {middle with todo := .stmt right :: c.todo} t) :
    RootPath.Prefix allowed {c with todo := .stmt (.seq left right) :: c.todo} t := by
  have rest : Steps inlineProgram second.count middle t := by
    simpa only [Split.restore_todo todo] using second.path
  exact ⟨first.count+1+second.count,(Steps.cons (step_seq inlineProgram c left right) first.path).trans rest,
    first.bytes.trans second.bytes⟩


end SInline.RootPath
