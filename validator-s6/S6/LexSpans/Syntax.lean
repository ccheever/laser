import S6.LexSpans.FrontJoint
import S6.LexSpans.FrontTrim
import S6.LexSpans.BlankSource

/-!
[observed] These projections are the independently source-checked frozen root
term. The source prefix equations are constructor equality, with no translation
or trusted front end used to construct the execution paths.
-- @ref LLP 0002.003.001#8-the-s6-pilot — bind every root certificate to the actual frozen surface body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine

private def rootLoop : Surface.Stmt := lexSpans.body[10]?.getD .continueLoop

def condition : Surface.Expr := match rootLoop with | .annotatedLoop e _ _ _ => e | _ => .boolean false
def invariants : List Surface.Expr := match rootLoop with | .annotatedLoop _ inv _ _ => inv | _ => []
def rank : Surface.Expr := match rootLoop with | .annotatedLoop _ _ rank _ => rank | _ => .num .size 0
def loopBody : List Surface.Stmt := match rootLoop with | .annotatedLoop _ _ _ body => body | _ => []
def eof : Surface.Stmt := lexSpans.body[11]?.getD .continueLoop
def result : Surface.Stmt := lexSpans.body[12]?.getD .continueLoop

theorem root_shape : lexSpans.body = lexSpans.body.take 10 ++ [.annotatedLoop condition invariants rank loopBody,eof,result] := rfl

theorem front_source_shape : loopBody.take 9 = frontSource := rfl

theorem first_half_source_shape : loopBody.take 4 = firstHalfSource := rfl
theorem trim_position_source_shape : (loopBody.drop 4).take 2 = trimPositionSource := rfl

theorem whitespace_source_shape : (loopBody.drop 6).take 2 =
    [.letMut "tab" (.boolean false),.annotatedLoop spaceCondition spaceInvariants spaceRank spaceBody] := rfl

theorem blank_source_shape : loopBody[8]? = some (.branch blankCondition blankBody []) := rfl

end S6.LexSpans
