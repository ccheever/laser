import S6.SurfaceEval

/-!
[observed] Transcriptions of the checked-in definitions, with source names and
signatures. The printer literals are checked independently by check_source.py.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 round trip from surface terms.
-/
set_option cbv.maxSteps 2000000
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

def letter : Function := ⟨"letter", [⟨"c",.int .u8,false⟩], some .bool, [.result letterExpr],false,[]⟩
def digit : Function := ⟨"digit", [⟨"c",.int .u8,false⟩], some .bool, [.result digitExpr],false,[]⟩
def word : Function := ⟨"word", [⟨"c",.int .u8,false⟩], some .bool, [.result wordExpr],false,[]⟩

def atFn : Function := ⟨"at", [⟨"b",.bytes,false⟩,⟨"i",.int .size,false⟩], some (.int .u8),
  [.branch (binary .lt (.var "i") (.len "b"))
    [.result (.index "b" (.var "i"))] [.result (byte 0)]],false,[]⟩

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
   .result (.var "i")],false,[]⟩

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
  [.branch (binary .eq (.field "s" "nref") (size 0)) emitBody []],false,[]⟩

-- @ref LLP 0002.003.001#8-the-s6-pilot — discriminator terms are independent of the frozen IR.
def frame : Function := ⟨"frame",
  [⟨"toks",.tokens,true⟩,⟨"at",.int .size,false⟩,⟨"depth",.int .u32,false⟩], none,
  [.set (.element "toks" (.var "at") "start") (.var "depth"),
   .set (.element "toks" (.var "at") "end") (.num .u32 0),
   .set (.element "toks" (.var "at") "line") (.num .u32 0),
   .set (.element "toks" (.var "at") "col_kind") (.num .u32 0)],false,[]⟩

private def i : Expr := .var "i"
private def frames : Expr := .var "frames"
private def depth : Expr := .var "depth"
private def limit : Expr := .var "limit"
private def scratch : Expr := .var "scratch"
private def u32 (n : Nat) : Expr := .num .u32 n

def templateTop : Expr := binary .sub (binary .add scratch frames) (size 1)
def templateFrame (d : Nat) : Stmt := .invoke "frame" [.var "toks",binary .add scratch frames,u32 d]
def templateCursorInv : Expr := binary .andThen
  (binary .le i (binary .add limit (size 1)))
  (binary .le (binary .add limit (size 1)) (.len "b"))
def templateFramesInv : Expr := binary .andThen
  (binary .ge frames (size 1)) (binary .le frames (binary .sub limit (.var "start")))
def templateRank : Expr := binary .sub (binary .add limit (size 1)) i

def templateQuote : List Stmt := [
  .addAssign (.local "i") (size 1),
  .annotatedLoop (binary .andThen (binary .lt i limit) (binary .ne (.index "b" i) (byte 34)))
    [templateCursorInv] templateRank
    [.addAssign (.local "i") (.conditional (binary .eq (.index "b" i) (byte 92)) (size 2) (size 1))],
  .branch (binary .ge i limit) [.earlyReturn .noneSize] []]

def templateZero : List Stmt := [
  .elseIf (binary .eq c (byte 96))
    [.subAssign (.local "frames") (size 1),
     .branch (binary .eq frames (size 0)) [.earlyReturn (.someSize (binary .add i (size 1)))] []]
    (.branch (binary .andThen (binary .eq c (byte 36))
      (binary .eq (.call "at" [.var "b",binary .add i (size 1)]) (byte 123)))
      [templateFrame 1,.addAssign (.local "frames") (size 1),.addAssign (.local "i") (size 1)] [])]

def templateNonzero : List Stmt := [
  .elseIf (binary .eq c (byte 123))
    [.set (.element "toks" templateTop "start") (binary .add depth (u32 1))]
    (.elseIf (binary .eq c (byte 125))
      [.branch (binary .eq depth (u32 1)) [.subAssign (.local "frames") (size 1)]
        [.set (.element "toks" templateTop "start") (binary .sub depth (u32 1))]]
      (.elseIf (binary .eq c (byte 96))
        [templateFrame 0,.addAssign (.local "frames") (size 1)]
        (.branch (binary .eq c (byte 34)) templateQuote [])))]

def templateBody : List Stmt := [
  .binding false "c" none (.index "b" i),
  .branch (binary .eq c (byte 92)) [.addAssign (.local "i") (size 2),.continueLoop] [],
  .binding false "depth" none (.element "toks" templateTop "start"),
  .branch (binary .eq depth (u32 0)) templateZero templateNonzero,
  .addAssign (.local "i") (size 1)]

def templateEnd : Function := ⟨"template_end",
  [⟨"b",.bytes,false⟩,⟨"start",.int .size,false⟩,⟨"limit",.int .size,false⟩,
   ⟨"scratch",.int .size,false⟩,⟨"toks",.tokens,true⟩], some .optionSize,
  [.binding true "frames" (some (.int .size)) (size 1),
   .invoke "frame" [.var "toks",scratch,u32 0],
   .letMut "i" (binary .add (.var "start") (size 1)),
   .annotatedLoop (binary .lt i limit) [templateCursorInv,templateFramesInv] templateRank templateBody,
   .result .noneSize],false,[]⟩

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
def frameText : String := "fn frame(inout toks: List<Token>, at: size, depth: u32) {\ntoks[at].start = depth\ntoks[at].end = 0\ntoks[at].line = 0\ntoks[at].col_kind = 0\n}"
theorem frame_roundTrip : frame.print = frameText := rfl

def templateEndText : String := "fn template_end(b: []u8, start: size, limit: size, scratch: size, inout toks: List<Token>) -> Option<size> {\nlet mut frames: size = 1\nframe(toks, scratch, 0)\nlet mut i = start + 1\nwhile i < limit invariant i <= limit + 1 && limit + 1 <= b.len() invariant frames >= 1 && frames <= limit - start decreases limit + 1 - i {\nlet c = b[i]\nif c == 92 {\ni += 2\ncontinue\n}\nlet depth = toks[scratch + frames - 1].start\nif depth == 0 {\nif c == 96 {\nframes -= 1\nif frames == 0 {\nreturn Some(i + 1)\n}\n} else if c == 36 && at(b, i + 1) == 123 {\nframe(toks, scratch + frames, 1)\nframes += 1\ni += 1\n}\n} else {\nif c == 123 {\ntoks[scratch + frames - 1].start = depth + 1\n} else if c == 125 {\nif depth == 1 {\nframes -= 1\n} else {\ntoks[scratch + frames - 1].start = depth - 1\n}\n} else if c == 96 {\nframe(toks, scratch + frames, 0)\nframes += 1\n} else if c == 34 {\ni += 1\nwhile i < limit && b[i] != 34 invariant i <= limit + 1 && limit + 1 <= b.len() decreases limit + 1 - i {\ni += if b[i] == 92 {\n2\n} else {\n1\n}\n}\nif i >= limit {\nreturn None\n}\n}\n}\ni += 1\n}\nNone\n}"
set_option maxHeartbeats 2000000 in
theorem template_end_roundTrip : templateEnd.print = templateEndText := by cbv

end S6.Pilot
