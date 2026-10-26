import S4Homes.Recipe.Contracts

/-!
[observed] The new flags affect expression recipes only. Home reads/writes
and descriptor materialization erase those flags exactly.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved homes representation unchanged.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1
set_option Elab.async false

theorem readHome_options (options : LoweringOptions) (wide : options.wideHomes = true)
    (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    readHome options frame home dst = readHome nozeroWide frame home dst := by
  simp only [readHome, wide, nozeroWide, ite_true]

theorem writeHome_options (options : LoweringOptions) (wide : options.wideHomes = true)
    (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    writeHome options frame home src = writeHome nozeroWide frame home src := by
  simp only [writeHome, wide, nozeroWide, ite_true]

theorem bufferPart_options (ctx : S4Homes.Context) (options : LoweringOptions)
    (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    bufferPart {ctx with options := options} buffer length dst = bufferPart ctx buffer length dst := rfl

theorem expressionType_options (ctx : S4Homes.Context) (options : LoweringOptions) (expr : Expr) :
    expressionType {ctx with options := options} expr = expressionType ctx expr := by
  cases expr with
  | unary op sign arg =>
    simp only [expressionType, expressionType_options ctx options arg]
  | binary op sign lhs rhs =>
    simp only [expressionType, expressionType_options ctx options lhs]
  | lit value => cases value <;> rfl
  | _ => rfl
termination_by structural expr

theorem nozeroWide_program (p : Program) (candidate : AllocationCandidate) :
    configuredProgram nozeroWide p candidate = lowerProgram nozeroWide p candidate := rfl

#print axioms readHome_options
#print axioms writeHome_options
#print axioms expressionType_options
#print axioms nozeroWide_program
end Validator.Lower.FragmentV1.S4Homes.Recipe
