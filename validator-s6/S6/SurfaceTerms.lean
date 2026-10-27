import S6.SurfaceEval

/-!
[observed] Transcriptions of the checked-in definitions, with source names and
signatures. The printer literals are checked independently by check_source.py.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 round trip from surface terms.
-/
set_option maxRecDepth 16384

namespace S6.Pilot
open Surface

private def c : Expr := .var "c"
private def byte (n : Nat) : Expr := .num .u8 n
private def size (n : Nat) : Expr := .num .size n
private def binary := Expr.binary

def letterExpr : Expr := binary .orElse
  (binary .andThen (binary .ge c (byte 65)) (binary .le c (byte 90)))
  (binary .andThen (binary .ge c (byte 97)) (binary .le c (byte 122)))
def digitExpr : Expr := binary .andThen (binary .ge c (byte 48)) (binary .le c (byte 57))
def wordExpr : Expr := binary .orElse
  (binary .orElse (.call "letter" [c]) (.call "digit" [c])) (binary .eq c (byte 95))

def letter : Function := ⟨"letter", [⟨"c",.int .u8,false⟩], some .bool, [.result letterExpr]⟩
def digit : Function := ⟨"digit", [⟨"c",.int .u8,false⟩], some .bool, [.result digitExpr]⟩
def word : Function := ⟨"word", [⟨"c",.int .u8,false⟩], some .bool, [.result wordExpr]⟩

def atFn : Function := ⟨"at", [⟨"b",.bytes,false⟩,⟨"i",.int .size,false⟩], some (.int .u8),
  [.branch (binary .lt (.var "i") (.len "b"))
    [.result (.index "b" (.var "i"))] [.result (byte 0)]]⟩

def identTail : Expr := binary .orElse (.call "word" [.index "b" (.var "i")])
  (binary .andThen (binary .eq (.index "b" (.var "i")) (byte 45))
    (.call "letter" [.call "at" [.var "b", binary .add (.var "i") (size 1)]]))

def identCondition : Expr := binary .andThen (binary .lt (.var "i") (.var "limit")) (.group identTail)

def identInvariant : Expr := binary .andThen (binary .le (.var "i") (.var "limit"))
  (binary .le (.var "limit") (.len "b"))

def identRank : Expr := binary .sub (.var "limit") (.var "i")

def identBody : List Stmt := [.addAssign (.local "i") (size 1)]

def identEnd : Function := ⟨"ident_end",
  [⟨"b",.bytes,false⟩,⟨"start",.int .size,false⟩,⟨"limit",.int .size,false⟩], some (.int .size),
  [.letMut "i" (.var "start"), .loop identCondition identInvariant identRank identBody,
   .result (.var "i")]⟩

def conversion (name : String) : Expr := .unwrap (.tryU32 (.var name))

def emitBody : List Stmt := [
  .set (.element "toks" (.field "s" "ntok") "start") (conversion "begin"),
  .set (.element "toks" (.field "s" "ntok") "end") (conversion "end"),
  .set (.element "toks" (.field "s" "ntok") "line") (.field "s" "line"),
  .set (.element "toks" (.field "s" "ntok") "col_kind")
    (binary .bitOr (binary .shl (conversion "col") (.num .i53 8)) (.var "kind")),
  .addAssign (.field "s" "ntok") (size 1)]

def emit : Function := ⟨"emit",
  [⟨"toks",.tokens,true⟩,⟨"kind",.int .u32,false⟩,⟨"begin",.int .size,false⟩,
   ⟨"end",.int .size,false⟩,⟨"col",.int .size,false⟩,⟨"s",.state,true⟩], none,
  [.branch (binary .eq (.field "s" "nref") (size 0)) emitBody []]⟩

def tokenDecl : RecordDecl := ⟨"Token",true,["Eq","Clone","Debug"],
  [("start",.int .u32),("end",.int .u32),("line",.int .u32),("col_kind",.int .u32)]⟩
def stateDecl : RecordDecl := ⟨"State",false,["Eq","Clone","Debug"],
  [("ntok",.int .size),("nref",.int .size),("depth",.int .size),("line",.int .u32),
   ("base",.int .size),("seen",.int .size),("first",.int .u32),("second",.int .u32)]⟩

def tokenDeclText : String := "#[derive(Eq, Clone, Debug)]\npub value type Token = {\nstart: u32,\nend: u32,\nline: u32,\ncol_kind: u32,\n}"
def stateDeclText : String := "#[derive(Eq, Clone, Debug)]\nvalue type State = {\nntok: size,\nnref: size,\ndepth: size,\nline: u32,\nbase: size,\nseen: size,\nfirst: u32,\nsecond: u32,\n}"

theorem tokenDecl_roundTrip : tokenDecl.print = tokenDeclText := rfl
theorem stateDecl_roundTrip : stateDecl.print = stateDeclText := rfl

def predicates : Surface.Program := [letter,digit,word,atFn]
def functions : Surface.Program := predicates ++ [identEnd,emit]

def letterText : String := "fn letter(c: u8) -> bool {\nc >= 65 && c <= 90 || c >= 97 && c <= 122\n}"
def digitText : String := "fn digit(c: u8) -> bool {\nc >= 48 && c <= 57\n}"
def wordText : String := "fn word(c: u8) -> bool {\nletter(c) || digit(c) || c == 95\n}"
def atText : String := "fn at(b: []u8, i: size) -> u8 {\nif i < b.len() {\nb[i]\n} else {\n0\n}\n}"
def identEndText : String := "fn ident_end(b: []u8, start: size, limit: size) -> size {\nlet mut i = start\nwhile i < limit && (word(b[i]) || b[i] == 45 && letter(at(b, i + 1))) invariant i <= limit && limit <= b.len() decreases limit - i {\ni += 1\n}\ni\n}"
def emitText : String := "fn emit(inout toks: List<Token>, kind: u32, begin: size, end: size, col: size, inout s: State) {\nif s.nref == 0 {\ntoks[s.ntok].start = u32.try_from(begin).unwrap()\ntoks[s.ntok].end = u32.try_from(end).unwrap()\ntoks[s.ntok].line = s.line\ntoks[s.ntok].col_kind = u32.try_from(col).unwrap() << 8 | kind\ns.ntok += 1\n}\n}"

theorem letter_roundTrip : letter.print = letterText := rfl
theorem digit_roundTrip : digit.print = digitText := rfl
theorem word_roundTrip : word.print = wordText := rfl
theorem at_roundTrip : atFn.print = atText := rfl
theorem ident_end_roundTrip : identEnd.print = identEndText := rfl
theorem emit_roundTrip : emit.print = emitText := rfl

#print axioms ident_end_roundTrip
#print axioms emit_roundTrip
end S6.Pilot
