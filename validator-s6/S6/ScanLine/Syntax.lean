import S6.ScanLine.Entry

/-!
[observed] All source fragments below are projections of the independently
bound `scanLine` term. Shape equalities prevent drift into a second lexer.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the frozen source constructor tree.
-/
namespace S6.ScanLine
open S6.Surface S6.Pilot

def loopStmt : Surface.Stmt := (scanLine.body[1]?).getD .breakLoop
def loopBody : List Surface.Stmt := match loopStmt with
  | .annotatedLoop _ _ _ body => body
  | _ => []
def condition : Surface.Expr := match loopStmt with
  | .annotatedLoop e _ _ _ => e
  | _ => .boolean false
def invariants : List Surface.Expr := match loopStmt with
  | .annotatedLoop _ inv _ _ => inv
  | _ => []
def rank : Surface.Expr := match loopStmt with
  | .annotatedLoop _ _ e _ => e
  | _ => .num .size 0

def whitespace : List Surface.Stmt := match (loopBody[1]?).getD .breakLoop with
  | .branch _ yes _ => yes
  | _ => []
def dispatch : Surface.Stmt := (loopBody[7]?).getD .breakLoop
def identifier : List Surface.Stmt := match dispatch with
  | .elseIf _ yes _ => yes
  | _ => []
def decimalDispatch : Surface.Stmt := match dispatch with
  | .elseIf _ _ no => no
  | _ => .breakLoop
def decimal : List Surface.Stmt := match decimalDispatch with
  | .elseIf _ yes _ => yes
  | _ => []
def quoteDispatch : Surface.Stmt := match decimalDispatch with
  | .elseIf _ _ no => no
  | _ => .breakLoop
def quoted : List Surface.Stmt := match quoteDispatch with
  | .elseIf _ yes _ => yes
  | _ => []
def templateDispatch : Surface.Stmt := match quoteDispatch with
  | .elseIf _ _ no => no
  | _ => .breakLoop
def template : List Surface.Stmt := match templateDispatch with
  | .elseIf _ yes _ => yes
  | _ => []
def colorDispatch : Surface.Stmt := match templateDispatch with
  | .elseIf _ _ no => no
  | _ => .breakLoop
def color : List Surface.Stmt := match colorDispatch with
  | .branch _ yes _ => yes
  | _ => []
def punctuation : List Surface.Stmt := match colorDispatch with
  | .branch _ _ no => no
  | _ => []
def commit : List Surface.Stmt := loopBody.drop 8

def quoteLoopStmt : Surface.Stmt := (quoted[2]?).getD .breakLoop
def quoteBody : List Surface.Stmt := match quoteLoopStmt with
  | .annotatedLoop _ _ _ body => body
  | _ => []
def quoteEscape : List Surface.Stmt := match (quoteBody[3]?).getD .breakLoop with
  | .branch _ yes _ => yes
  | _ => []
def invalidEscape : Surface.Expr := match (quoteEscape[3]?).getD .breakLoop with
  | .branch e _ _ => e
  | _ => .boolean true

theorem quote_body_shape : quoteBody = [
    .binding false "ch" none (.index "b" (.var "i")),
    .addAssign (.local "i") (.num .size 1),
    .branch (.binary .eq (.var "ch") (.num .u8 34))
      [.set (.local "closed") (.boolean true),.breakLoop] [],
    .branch (.binary .eq (.var "ch") (.num .u8 92)) quoteEscape []] := rfl

theorem quote_escape_shape : quoteEscape = [
    .branch (.binary .eq (.var "i") (.var "end")) [.earlyReturn (.num .u32 4)] [],
    .binding false "escaped" none (.index "b" (.var "i")),
    .addAssign (.local "i") (.num .size 1),
    .branch invalidEscape [.earlyReturn (.num .u32 4)] []] := rfl

theorem quote_loop_shape : quoteLoopStmt =
    .annotatedLoop condition invariants rank quoteBody := rfl

theorem quoted_shape : quoted = [
    .addAssign (.local "i") (.num .size 1),
    .letMut "closed" (.boolean false),quoteLoopStmt,
    .branch (.unary .not (.var "closed")) [.earlyReturn (.num .u32 5)] [],
    .set (.local "kind") (.num .u32 3)] := rfl

theorem scan_line_shape : scanLine.body = [
    .letMut "i" (.var "start"),
    .annotatedLoop condition invariants rank loopBody,
    .result (.num .u32 0)] := rfl

theorem whitespace_shape : whitespace = [
    .addAssign (.local "i") (.num .size 1), .continueLoop] := rfl

theorem loop_body_shape : loopBody =
    loopBody.take 7 ++ dispatch :: commit := rfl

theorem dispatch_shape : dispatch = .elseIf
    (.binary .orElse (.binary .orElse (.call "letter" [.var "c"])
      (.binary .eq (.var "c") (.num .u8 95)))
      (.binary .gt (.var "vendor") (.var "i"))) identifier decimalDispatch := rfl

theorem decimal_dispatch_shape : decimalDispatch =
    .elseIf (.call "digit" [.var "c"]) decimal quoteDispatch := rfl

theorem quote_dispatch_shape : quoteDispatch =
    .elseIf (.binary .eq (.var "c") (.num .u8 34)) quoted templateDispatch := rfl

theorem template_dispatch_shape : templateDispatch =
    .elseIf (.binary .eq (.var "c") (.num .u8 96)) template colorDispatch := rfl

theorem color_dispatch_shape : colorDispatch =
    .branch (.binary .eq (.var "c") (.num .u8 35)) color punctuation := rfl

theorem identifier_shape : identifier = [
    .set (.local "i") (.conditional (.binary .gt (.var "vendor") (.var "i"))
      (.var "vendor") (.call "ident_end" [.var "b",.var "i",.var "end"])),
    .set (.local "kind") (.num .u32 1)] := rfl

end S6.ScanLine
