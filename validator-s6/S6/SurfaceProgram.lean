import S6.SurfaceTerms
import S6.SurfaceTermsScan
import S6.SurfaceTermsNumber
import S6.SurfaceTermsLexer

/-!
[observed] Complete source declaration/function closure. The original pilot
programs remain available for its byte-identical headline statements.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — freeze the surface before parallel refinements.
-/
namespace S6.Pilot
open Surface Validator.Showcase.FragmentV1

def fullProgram : Surface.Program := [letter,digit,hexFn,spaceFn,word,atFn,identEnd,
  frame,templateEnd,declaration,vendorEnd,trimmedEnd,punct,emit,scanLine,lexSpans,
  thresholdDigit,numberOverflows]

def fullLayouts : List Layout := [sourceLayout,tokenLayout,refusalLayout,levelLayout]

def declarations : List RecordDecl := [tokenDecl,stateDecl,refusalDecl,levelDecl,lexOutDecl]

theorem full_program_count : fullProgram.length = 18 := rfl

def sourceFieldType : STy → Option Ty
  | .int .u8 => some (.int .w8 .unsigned)
  | .int .u32 => some (.int .w32 .unsigned)
  | .int .size => some (.int .w64 .unsigned .size)
  | .int .i64 => some (.int .w64 .signed)
  | .int .i53 => some (.int .w64 .signed .i53)
  | .bool => some .bool
  | _ => none

def recordSchema (d : RecordDecl) (l : Layout) : Bool :=
  d.name == l.name && d.fields.length == l.fields.length &&
  (d.fields.zip l.fields).all (fun ((n,t),f) => n == f.name && sourceFieldType t == some f.ty)

theorem token_full_schema : recordSchema tokenDecl tokenLayout = true := rfl
theorem refusal_schema : recordSchema refusalDecl refusalLayout = true := rfl
theorem level_schema : recordSchema levelDecl levelLayout = true := rfl

theorem lexOut_schema : lexOutDecl.fields =
    [("ntok",.int .size),("nref",.int .size),("consumed",.int .size)] := rfl

end S6.Pilot
