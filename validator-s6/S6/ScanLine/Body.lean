import S6.ScanLine.EarlyBodies
import S6.ScanLine.TokenBody

-- @ref LLP 0002.003.001#8-the-s6-pilot — all outer-body arms join without branch histories.
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer S6.Surface
set_option backward.isDefEq.respectTransparency false

variable {start : Nat}

theorem body_joint (callees : Callees) (header : LoopHeader a initial start finish available c s current cursor bad)
    (todo : c.todo=ScanSplit.marker finish cursor rest) (inside : cursor < finish) :
    BodyResult a initial start finish available c s current cursor bad rest := by
  by_cases space : spaceByte (byteAt a c.state.mem cursor)=true
  · exact whitespace_body callees header todo inside space
  · have nonspace : spaceByte (byteAt a c.state.mem cursor)=false := Bool.eq_false_iff.mpr space
    by_cases comment : commentFlag a c.state.mem cursor=true
    · exact comment_body callees header todo inside nonspace comment
    · exact token_body callees header todo inside nonspace (Bool.eq_false_iff.mpr comment)

#print axioms body_joint
end S6.ScanLine
