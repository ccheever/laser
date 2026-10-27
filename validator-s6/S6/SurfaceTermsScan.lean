import S6.SurfaceSyntax

/-!
[observed] Surface transcriptions, bound independently to checked-in bytes.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — complete S6 source binding.
-/
namespace S6.Pilot
open Surface
set_option cbv.maxSteps 2000000
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def hexFn : Function := {
  name := "hex", params := [⟨"c", .int .u8, false⟩], result := (some (.bool)),
  body := [
    .result (.binary .orElse (.binary .orElse (.call "digit" [(.var "c")]) (.binary .andThen (.binary .ge (.var "c") (.num .u8
      65)) (.binary .le (.var "c") (.num .u8 70)))) (.binary .andThen (.binary .ge (.var "c") (.num .u8 97)) (.binary .le (.var
      "c") (.num .u8 102))))] }

def hexFnText : String := "fn hex(c: u8) -> bool {\ndigit(c) || c >= 65 && c <= 70 || c >= 97 && c <= 102\n}"
theorem hex_roundTrip : hexFn.print = hexFnText := by cbv

def spaceFn : Function := {
  name := "space", params := [⟨"c", .int .u8, false⟩], result := (some (.bool)),
  body := [
    .result (.binary .orElse (.binary .eq (.var "c") (.num .u8 32)) (.binary .eq (.var "c") (.num .u8 9)))] }

def spaceFnText : String := "fn space(c: u8) -> bool {\nc == 32 || c == 9\n}"
theorem space_roundTrip : spaceFn.print = spaceFnText := by cbv

def declaration : Function := {
  name := "declaration", params := [⟨"b", .bytes, false⟩, ⟨"start", .int .size, false⟩, ⟨"limit", .int .size, false⟩], result :=
    (some (.bool)),
  body := [
    .letMut "end" (.var "start"),
    .annotatedLoop (.binary .andThen (.binary .lt (.var "end") (.var "limit")) (.group (.binary .orElse (.call "letter" [(.index
      "b" (.var "end"))]) (.call "digit" [(.index "b" (.var "end"))])))) [(.binary .andThen (.binary .le (.var "end") (.var
      "limit")) (.binary .le (.var "limit") (.len "b")))] (.binary .sub (.var "limit") (.var "end")) [
    .addAssign (.local "end") (.num .size 1)],
    .binding false "count" none (.binary .sub (.var "end") (.var "start")),
    .result (.binary .orElse (.binary .orElse (.binary .orElse (.binary .orElse (.binary .orElse (.binary .andThen (.binary
      .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen
      (.binary .andThen (.binary .eq (.var "count") (.num .size 9)) (.binary .eq (.index "b" (.binary .add (.var "start") (.num
      .size 0))) (.num .u8 99))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 1))) (.num .u8 111))) (.binary
      .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8 109))) (.binary .eq (.index "b" (.binary .add (.var
      "start") (.num .size 3))) (.num .u8 112))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 4))) (.num .u8
      111))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 5))) (.num .u8 110))) (.binary .eq (.index "b"
      (.binary .add (.var "start") (.num .size 6))) (.num .u8 101))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num
      .size 7))) (.num .u8 110))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 8))) (.num .u8 116)))
      (.newline (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .eq (.var "count") (.num .size
      4)) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 0))) (.num .u8 102))) (.binary .eq (.index "b"
      (.binary .add (.var "start") (.num .size 1))) (.num .u8 111))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num
      .size 2))) (.num .u8 110))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 3))) (.num .u8 116)))))
      (.newline (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .eq (.var
      "count") (.num .size 5)) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 0))) (.num .u8 115))) (.binary
      .eq (.index "b" (.binary .add (.var "start") (.num .size 1))) (.num .u8 104))) (.binary .eq (.index "b" (.binary .add (.var
      "start") (.num .size 2))) (.num .u8 97))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 3))) (.num .u8
      112))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 4))) (.num .u8 101))))) (.newline (.binary .andThen
      (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .eq (.var "count") (.num .size 5)) (.binary
      .eq (.index "b" (.binary .add (.var "start") (.num .size 0))) (.num .u8 115))) (.binary .eq (.index "b" (.binary .add (.var
      "start") (.num .size 1))) (.num .u8 116))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8
      121))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 3))) (.num .u8 108))) (.binary .eq (.index "b"
      (.binary .add (.var "start") (.num .size 4))) (.num .u8 101))))) (.newline (.binary .andThen (.binary .andThen (.binary .eq
      (.var "count") (.num .size 2)) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 0))) (.num .u8 102)))
      (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 1))) (.num .u8 110))))) (.newline (.binary .andThen
      (.binary .andThen (.binary .andThen (.binary .andThen (.binary .eq (.var "count") (.num .size 4)) (.binary .eq (.index "b"
      (.binary .add (.var "start") (.num .size 0))) (.num .u8 116))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num
      .size 1))) (.num .u8 101))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8 115))) (.binary
      .eq (.index "b" (.binary .add (.var "start") (.num .size 3))) (.num .u8 116)))))] }

def declarationText : String := "fn declaration(b: []u8, start: size, limit: size) -> bool {\nlet mut end = start\nwhile end < limit && (letter(b[end]) || digit(b[end])) invariant end <= limit && limit <= b.len() decreases limit - end {\nend += 1\n}\nlet count = end - start\ncount == 9 && b[start + 0] == 99 && b[start + 1] == 111 && b[start + 2] == 109 && b[start + 3] == 112 && b[start + 4] == 111 && b[start + 5] == 110 && b[start + 6] == 101 && b[start + 7] == 110 && b[start + 8] == 116 ||\ncount == 4 && b[start + 0] == 102 && b[start + 1] == 111 && b[start + 2] == 110 && b[start + 3] == 116 ||\ncount == 5 && b[start + 0] == 115 && b[start + 1] == 104 && b[start + 2] == 97 && b[start + 3] == 112 && b[start + 4] == 101 ||\ncount == 5 && b[start + 0] == 115 && b[start + 1] == 116 && b[start + 2] == 121 && b[start + 3] == 108 && b[start + 4] == 101 ||\ncount == 2 && b[start + 0] == 102 && b[start + 1] == 110 ||\ncount == 4 && b[start + 0] == 116 && b[start + 1] == 101 && b[start + 2] == 115 && b[start + 3] == 116\n}"
theorem declaration_roundTrip : declaration.print = declarationText := by cbv

def vendorEnd : Function := {
  name := "vendor_end", params := [⟨"b", .bytes, false⟩, ⟨"start", .int .size, false⟩, ⟨"limit", .int .size, false⟩], result :=
    (some (.int .size)),
  body := [
    .binding true "prefix" (some (.int .size)) (.num .size 0),
    .branch (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary
      .andThen (.binary .andThen (.binary .lt (.binary .add (.var "start") (.num .size 8)) (.var "limit")) (.binary .eq (.index
      "b" (.binary .add (.var "start") (.num .size 0))) (.num .u8 45))) (.binary .eq (.index "b" (.binary .add (.var "start")
      (.num .size 1))) (.num .u8 119))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8 101)))
      (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 3))) (.num .u8 98))) (.binary .eq (.index "b" (.binary
      .add (.var "start") (.num .size 4))) (.num .u8 107))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 5)))
      (.num .u8 105))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 6))) (.num .u8 116))) (.binary .eq
      (.index "b" (.binary .add (.var "start") (.num .size 7))) (.num .u8 45))) [
    .set (.local "prefix") (.num .size 8)] [],
    .branch (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary
      .andThen (.binary .lt (.binary .add (.var "start") (.num .size 7)) (.var "limit")) (.binary .eq (.index "b" (.binary .add
      (.var "start") (.num .size 0))) (.num .u8 45))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 1))) (.num
      .u8 97))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8 112))) (.binary .eq (.index "b"
      (.binary .add (.var "start") (.num .size 3))) (.num .u8 112))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num
      .size 4))) (.num .u8 108))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 5))) (.num .u8 101))) (.binary
      .eq (.index "b" (.binary .add (.var "start") (.num .size 6))) (.num .u8 45))) [
    .set (.local "prefix") (.num .size 7)] [],
    .branch (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary
      .andThen (.binary .lt (.binary .add (.var "start") (.num .size 7)) (.var "limit")) (.binary .eq (.index "b" (.binary .add
      (.var "start") (.num .size 0))) (.num .u8 45))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 1))) (.num
      .u8 101))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 2))) (.num .u8 120))) (.binary .eq (.index "b"
      (.binary .add (.var "start") (.num .size 3))) (.num .u8 97))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num
      .size 4))) (.num .u8 99))) (.binary .eq (.index "b" (.binary .add (.var "start") (.num .size 5))) (.num .u8 116))) (.binary
      .eq (.index "b" (.binary .add (.var "start") (.num .size 6))) (.num .u8 45))) [
    .set (.local "prefix") (.num .size 7)] [],
    .branch (.binary .orElse (.binary .eq (.var "prefix") (.num .size 0)) (.unary .not (.call "letter" [(.call "at" [(.var "b"),
      (.binary .add (.var "start") (.var "prefix"))])]))) [
    .earlyReturn (.var "start")] [],
    .binding false "end" none (.call "ident_end" [(.var "b"), (.binary .add (.var "start") (.var "prefix")), (.var "limit")]),
    .letMut "j" (.var "end"),
    .annotatedLoop (.binary .andThen (.binary .lt (.var "j") (.var "limit")) (.call "space" [(.index "b" (.var "j"))])) [(.binary
      .andThen (.binary .le (.var "j") (.var "limit")) (.binary .le (.var "limit") (.len "b")))] (.binary .sub (.var "limit")
      (.var "j")) [
    .addAssign (.local "j") (.num .size 1)],
    .branch (.binary .andThen (.binary .andThen (.binary .lt (.var "j") (.var "limit")) (.binary .eq (.index "b" (.var "j")) (.num
      .u8 61))) (.binary .ne (.call "at" [(.var "b"), (.binary .add (.var "j") (.num .size 1))]) (.num .u8 61))) [
    .result (.var "end")] [
    .result (.var "start")]] }

def vendorEndText : String := "fn vendor_end(b: []u8, start: size, limit: size) -> size {\nlet mut prefix: size = 0\nif start + 8 < limit && b[start + 0] == 45 && b[start + 1] == 119 && b[start + 2] == 101 && b[start + 3] == 98 && b[start + 4] == 107 && b[start + 5] == 105 && b[start + 6] == 116 && b[start + 7] == 45 {\nprefix = 8\n}\nif start + 7 < limit && b[start + 0] == 45 && b[start + 1] == 97 && b[start + 2] == 112 && b[start + 3] == 112 && b[start + 4] == 108 && b[start + 5] == 101 && b[start + 6] == 45 {\nprefix = 7\n}\nif start + 7 < limit && b[start + 0] == 45 && b[start + 1] == 101 && b[start + 2] == 120 && b[start + 3] == 97 && b[start + 4] == 99 && b[start + 5] == 116 && b[start + 6] == 45 {\nprefix = 7\n}\nif prefix == 0 || !letter(at(b, start + prefix)) {\nreturn start\n}\nlet end = ident_end(b, start + prefix, limit)\nlet mut j = end\nwhile j < limit && space(b[j]) invariant j <= limit && limit <= b.len() decreases limit - j {\nj += 1\n}\nif j < limit && b[j] == 61 && at(b, j + 1) != 61 {\nend\n} else {\nstart\n}\n}"
theorem vendor_end_roundTrip : vendorEnd.print = vendorEndText := by cbv

def trimmedEnd : Function := {
  name := "trimmed_end", params := [⟨"b", .bytes, false⟩, ⟨"begin", .int .size, false⟩, ⟨"finish", .int .size, false⟩], result :=
    (some (.int .size)),
  body := [
    .letMut "end" (.var "finish"),
    .annotatedLoop (.binary .gt (.var "end") (.var "begin")) [(.binary .andThen (.binary .andThen (.binary .le (.var "begin")
      (.var "end")) (.binary .le (.var "end") (.var "finish"))) (.binary .le (.var "finish") (.len "b")))] (.binary .sub (.var
      "end") (.var "begin")) [
    .binding false "c" none (.index "b" (.binary .sub (.var "end") (.num .size 1))),
    .branch (.binary .orElse (.binary .eq (.var "c") (.num .u8 32)) (.binary .andThen (.binary .ge (.var "c") (.num .u8 9))
      (.binary .le (.var "c") (.num .u8 13)))) [
    .subAssign (.local "end") (.num .size 1),
    .continueLoop] [],
    .branch (.binary .andThen (.binary .andThen (.binary .ge (.var "end") (.binary .add (.var "begin") (.num .size 2))) (.binary
      .eq (.index "b" (.binary .sub (.var "end") (.num .size 2))) (.num .u8 194))) (.group (.binary .orElse (.binary .eq (.var
      "c") (.num .u8 133)) (.binary .eq (.var "c") (.num .u8 160))))) [
    .subAssign (.local "end") (.num .size 2),
    .continueLoop] [],
    .branch (.binary .ge (.var "end") (.binary .add (.var "begin") (.num .size 3))) [
    .binding false "a" none (.index "b" (.binary .sub (.var "end") (.num .size 3))),
    .binding false "d" none (.index "b" (.binary .sub (.var "end") (.num .size 2))),
    .branch (.binary .orElse (.binary .orElse (.binary .orElse (.binary .andThen (.binary .andThen (.binary .eq (.var "a") (.num
      .u8 225)) (.binary .eq (.var "d") (.num .u8 154))) (.binary .eq (.var "c") (.num .u8 128))) (.newline (.binary .andThen
      (.binary .andThen (.binary .eq (.var "a") (.num .u8 226)) (.binary .eq (.var "d") (.num .u8 128))) (.group (.binary .orElse
      (.binary .orElse (.binary .orElse (.binary .andThen (.binary .ge (.var "c") (.num .u8 128)) (.binary .le (.var "c") (.num
      .u8 138))) (.binary .eq (.var "c") (.num .u8 168))) (.binary .eq (.var "c") (.num .u8 169))) (.binary .eq (.var "c") (.num
      .u8 175))))))) (.newline (.binary .andThen (.binary .andThen (.binary .eq (.var "a") (.num .u8 226)) (.binary .eq (.var "d")
      (.num .u8 129))) (.binary .eq (.var "c") (.num .u8 159))))) (.binary .andThen (.binary .andThen (.binary .eq (.var "a")
      (.num .u8 227)) (.binary .eq (.var "d") (.num .u8 128))) (.binary .eq (.var "c") (.num .u8 128)))) [
    .subAssign (.local "end") (.num .size 3),
    .continueLoop] []] [],
    .breakLoop],
    .result (.var "end")] }

def trimmedEndText : String := "fn trimmed_end(b: []u8, begin: size, finish: size) -> size {\nlet mut end = finish\nwhile end > begin invariant begin <= end && end <= finish && finish <= b.len() decreases end - begin {\nlet c = b[end - 1]\nif c == 32 || c >= 9 && c <= 13 {\nend -= 1\ncontinue\n}\nif end >= begin + 2 && b[end - 2] == 194 && (c == 133 || c == 160) {\nend -= 2\ncontinue\n}\nif end >= begin + 3 {\nlet a = b[end - 3]\nlet d = b[end - 2]\nif a == 225 && d == 154 && c == 128 ||\na == 226 && d == 128 && (c >= 128 && c <= 138 || c == 168 || c == 169 || c == 175) ||\na == 226 && d == 129 && c == 159 || a == 227 && d == 128 && c == 128 {\nend -= 3\ncontinue\n}\n}\nbreak\n}\nend\n}"
theorem trimmed_end_roundTrip : trimmedEnd.print = trimmedEndText := by cbv

def punct : Function := {
  name := "punct", params := [⟨"c", .int .u8, false⟩, ⟨"next", .int .u8, false⟩], result := (some (.int .u32)),
  body := [
    .branch (.binary .eq (.var "next") (.num .u8 61)) [
    .branch (.binary .eq (.var "c") (.num .u8 61)) [
    .earlyReturn (.num .u32 16)] [],
    .branch (.binary .eq (.var "c") (.num .u8 33)) [
    .earlyReturn (.num .u32 17)] [],
    .branch (.binary .eq (.var "c") (.num .u8 60)) [
    .earlyReturn (.num .u32 18)] [],
    .branch (.binary .eq (.var "c") (.num .u8 62)) [
    .earlyReturn (.num .u32 19)] []] [],
    .branch (.binary .andThen (.binary .eq (.var "c") (.num .u8 38)) (.binary .eq (.var "next") (.num .u8 38))) [
    .earlyReturn (.num .u32 20)] [],
    .branch (.binary .andThen (.binary .eq (.var "c") (.num .u8 124)) (.binary .eq (.var "next") (.num .u8 124))) [
    .earlyReturn (.num .u32 21)] [],
    .branch (.binary .andThen (.binary .eq (.var "c") (.num .u8 61)) (.binary .eq (.var "next") (.num .u8 62))) [
    .earlyReturn (.num .u32 22)] [],
    .result (.matchNat (.var "c") [
      (some 40, (.num .u32 23)),
      (some 41, (.num .u32 24)),
      (some 123, (.num .u32 25)),
      (some 125, (.num .u32 26)),
      (some 91, (.num .u32 27)),
      (some 93, (.num .u32 28)),
      (some 44, (.num .u32 29)),
      (some 58, (.num .u32 30)),
      (some 63, (.num .u32 31)),
      (some 46, (.num .u32 32)),
      (some 61, (.num .u32 33)),
      (some 43, (.num .u32 34)),
      (some 45, (.num .u32 35)),
      (some 42, (.num .u32 36)),
      (some 47, (.num .u32 37)),
      (some 37, (.num .u32 38)),
      (some 60, (.num .u32 39)),
      (some 62, (.num .u32 40)),
      (some 33, (.num .u32 41)),
      (none, (.num .u32 0))])] }

def punctText : String := "fn punct(c: u8, next: u8) -> u32 {\nif next == 61 {\nif c == 61 {\nreturn 16\n}\nif c == 33 {\nreturn 17\n}\nif c == 60 {\nreturn 18\n}\nif c == 62 {\nreturn 19\n}\n}\nif c == 38 && next == 38 {\nreturn 20\n}\nif c == 124 && next == 124 {\nreturn 21\n}\nif c == 61 && next == 62 {\nreturn 22\n}\nmatch c {\n40 => 23,\n41 => 24,\n123 => 25,\n125 => 26,\n91 => 27,\n93 => 28,\n44 => 29,\n58 => 30,\n63 => 31,\n46 => 32,\n61 => 33,\n43 => 34,\n45 => 35,\n42 => 36,\n47 => 37,\n37 => 38,\n60 => 39,\n62 => 40,\n33 => 41,\n_ => 0,\n}\n}"
theorem punct_roundTrip : punct.print = punctText := by cbv

end S6.Pilot
