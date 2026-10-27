import S6.Helpers.NumberSource

-- @ref LLP 0002.003.001#8-the-s6-pilot — constructor subterms are certified against the frozen source transcription.
namespace S6.Pilot.NumberJoint
open Surface

def mantissaInitial : List Surface.Stmt := [
  .binding true "integer_digits" (some (.int .i64)) (.num .i64 0),
  .binding true "zeros" (some (.int .i64)) (.num .i64 0),
  .binding true "significant" (some (.int .size)) (.num .size 0),
  .letMut "fraction" (.boolean false),
  .binding true "comparison" (some (.int .i64)) (.num .i64 0),
  .letMut "pos" (.var "begin")]

def numericInvariant : List Surface.Expr := [.binary .andThen (.binary .le (.var "pos") (.var "end")) (.binary .le (.var "end") (.len "b"))]
def numericRank : Surface.Expr := .binary .sub (.var "end") (.var "pos")
def mantissaCondition : Surface.Expr := .binary .andThen (.binary .andThen (.binary .lt (.var "pos") (.var "end"))
  (.binary .ne (.index "b" (.var "pos")) (.num .u8 101))) (.binary .ne (.index "b" (.var "pos")) (.num .u8 69))
def comparisonTail : List Surface.Stmt := [
  .branch (.binary .eq (.var "comparison") (.num .i64 0)) [
    .binding false "t" none (.call "threshold_digit" [.var "significant"]),
    .elseIf (.binary .lt (.var "d") (.var "t")) [.set (.local "comparison") (.unary .neg (.num .i64 1))]
      (.branch (.binary .gt (.var "d") (.var "t")) [.set (.local "comparison") (.num .i64 1)] [])] [],
  .addAssign (.local "significant") (.num .size 1)]
def zerosTail : List Surface.Stmt := [
  .branch (.binary .andThen (.binary .eq (.var "significant") (.num .size 0)) (.binary .eq (.var "d") (.num .u8 48)))
    [.addAssign (.local "zeros") (.num .i64 1),.continueLoop] []] ++ comparisonTail

def integerTail : List Surface.Stmt := [.branch (.unary .not (.var "fraction")) [.addAssign (.local "integer_digits") (.num .i64 1)] []] ++ zerosTail

def mantissaBody : List Surface.Stmt := [
  .binding false "d" none (.index "b" (.var "pos")),
  .addAssign (.local "pos") (.num .size 1),
  .branch (.binary .eq (.var "d") (.num .u8 46)) [.set (.local "fraction") (.boolean true),.continueLoop] []] ++ integerTail

def exponentCondition : Surface.Expr := .binary .lt (.var "pos") (.var "end")
def exponentBody : List Surface.Stmt := [
  .branch (.binary .lt (.var "exponent") (.num .i64 65536)) [
    .set (.local "exponent") (.binary .add (.binary .mul (.var "exponent") (.num .i64 10))
      (.cast (.group (.binary .sub (.index "b" (.var "pos")) (.num .u8 48))) .i64))] [],
  .addAssign (.local "pos") (.num .size 1)]
def exponentPrefix : List Surface.Stmt := [
  .addAssign (.local "pos") (.num .size 1),
  .binding false "negative" none (.binary .eq (.index "b" (.var "pos")) (.num .u8 45)),
  .branch (.binary .orElse (.binary .eq (.index "b" (.var "pos")) (.num .u8 43)) (.binary .eq (.index "b" (.var "pos")) (.num .u8 45)))
    [.addAssign (.local "pos") (.num .size 1)] []]
def exponentSign : List Surface.Stmt := [.branch (.var "negative") [.set (.local "exponent") (.unary .neg (.var "exponent"))] []]
def exponentBranch : List Surface.Stmt := exponentPrefix ++ [.annotatedLoop exponentCondition numericInvariant numericRank exponentBody] ++ exponentSign

def paddingCondition : Surface.Expr := .binary .lt (.var "significant") (.num .size 309)
def paddingInvariant : List Surface.Expr := [.binary .le (.var "significant") (.num .size 309)]
def paddingRank : Surface.Expr := .binary .sub (.num .size 309) (.var "significant")
def paddingBody : List Surface.Stmt := [
  .branch (.binary .ne (.call "threshold_digit" [.var "significant"]) (.num .u8 48)) [.earlyReturn (.boolean false)] [],
  .addAssign (.local "significant") (.num .size 1)]
def numberTail : List Surface.Stmt := [
  .binding false "order" none (.binary .add (.binary .sub (.var "integer_digits") (.var "zeros")) (.var "exponent")),
  .branch (.binary .ne (.var "order") (.num .i64 309)) [.earlyReturn (.binary .gt (.var "order") (.num .i64 309))] [],
  .branch (.binary .andThen (.binary .eq (.var "comparison") (.num .i64 0)) (.binary .lt (.var "significant") (.num .size 309)))
    [.annotatedLoop paddingCondition paddingInvariant paddingRank paddingBody] [],
  .result (.binary .ge (.var "comparison") (.num .i64 0))]
def afterMantissa : List Surface.Stmt := [
  .branch (.binary .eq (.var "significant") (.num .size 0)) [.earlyReturn (.boolean false)] [],
  .binding true "exponent" (some (.int .i64)) (.num .i64 0),
  .branch exponentCondition exponentBranch []] ++ numberTail

theorem number_source_parts : numberOverflows.body = mantissaInitial ++
    [.annotatedLoop mantissaCondition numericInvariant numericRank mantissaBody] ++ afterMantissa := rfl

#print axioms number_source_parts
end S6.Pilot.NumberJoint
