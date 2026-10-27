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

def scanLine : Function := {
  name := "scan_line", params := [⟨"b", .bytes, false⟩, ⟨"end", .int .size, false⟩, ⟨"start", .int .size, false⟩, ⟨"s", .state,
    true⟩, ⟨"toks", .tokens, true⟩, ⟨"bad_col", .int .u32, true⟩], result := (some (.int .u32)),
  body := [
    .letMut "i" (.var "start"),
    .annotatedLoop (.binary .lt (.var "i") (.var "end")) [(.binary .andThen (.binary .le (.var "i") (.var "end")) (.binary .le
      (.var "end") (.len "b")))] (.binary .sub (.var "end") (.var "i")) [
    .binding false "c" none (.index "b" (.var "i")),
    .branch (.call "space" [(.var "c")]) [
    .addAssign (.local "i") (.num .size 1),
    .continueLoop] [],
    .branch (.binary .andThen (.binary .eq (.var "c") (.num .u8 47)) (.binary .eq (.call "at" [(.var "b"), (.binary .add (.var
      "i") (.num .size 1))]) (.num .u8 47))) [
    .breakLoop] [],
    .binding false "begin" none (.var "i"),
    .set (.local "bad_col") (.unwrap (.tryU32 (.binary .add (.binary .sub (.var "begin") (.field "s" "base")) (.num .size 1)))),
    .binding false "vendor" none (.conditional (.binary .eq (.var "c") (.num .u8 45)) (.call "vendor_end" [(.var "b"), (.var "i"),
      (.var "end")]) (.var "i")),
    .binding true "kind" (some (.int .u32)) (.num .u32 0),
    .elseIf (.binary .orElse (.binary .orElse (.call "letter" [(.var "c")]) (.binary .eq (.var "c") (.num .u8 95))) (.binary .gt
      (.var "vendor") (.var "i"))) [
    .set (.local "i") (.conditional (.binary .gt (.var "vendor") (.var "i")) (.var "vendor") (.call "ident_end" [(.var "b"), (.var
      "i"), (.var "end")])),
    .set (.local "kind") (.num .u32 1)] (.elseIf (.call "digit" [(.var "c")]) [
    .annotatedLoop (.binary .andThen (.binary .lt (.var "i") (.var "end")) (.call "digit" [(.index "b" (.var "i"))])) [(.binary
      .andThen (.binary .le (.var "i") (.var "end")) (.binary .le (.var "end") (.len "b")))] (.binary .sub (.var "end") (.var
      "i")) [
    .addAssign (.local "i") (.num .size 1)],
    .branch (.binary .andThen (.binary .andThen (.binary .lt (.binary .add (.var "i") (.num .size 1)) (.var "end")) (.binary .eq
      (.index "b" (.var "i")) (.num .u8 46))) (.call "digit" [(.index "b" (.binary .add (.var "i") (.num .size 1)))])) [
    .addAssign (.local "i") (.num .size 1),
    .annotatedLoop (.binary .andThen (.binary .lt (.var "i") (.var "end")) (.call "digit" [(.index "b" (.var "i"))])) [(.binary
      .andThen (.binary .le (.var "i") (.var "end")) (.binary .le (.var "end") (.len "b")))] (.binary .sub (.var "end") (.var
      "i")) [
    .addAssign (.local "i") (.num .size 1)]] [],
    .letMut "exponent" (.boolean false),
    .branch (.binary .andThen (.binary .lt (.var "i") (.var "end")) (.group (.binary .orElse (.binary .eq (.index "b" (.var "i"))
      (.num .u8 101)) (.binary .eq (.index "b" (.var "i")) (.num .u8 69))))) [
    .letMut "j" (.binary .add (.var "i") (.num .size 1)),
    .branch (.binary .andThen (.binary .lt (.var "j") (.var "end")) (.group (.binary .orElse (.binary .eq (.index "b" (.var "j"))
      (.num .u8 43)) (.binary .eq (.index "b" (.var "j")) (.num .u8 45))))) [
    .addAssign (.local "j") (.num .size 1)] [],
    .branch (.binary .andThen (.binary .lt (.var "j") (.var "end")) (.call "digit" [(.index "b" (.var "j"))])) [
    .set (.local "exponent") (.boolean true),
    .set (.local "i") (.binary .add (.var "j") (.num .size 1)),
    .annotatedLoop (.binary .andThen (.binary .lt (.var "i") (.var "end")) (.call "digit" [(.index "b" (.var "i"))])) [(.binary
      .andThen (.binary .le (.var "i") (.var "end")) (.binary .le (.var "end") (.len "b")))] (.binary .sub (.var "end") (.var
      "i")) [
    .addAssign (.local "i") (.num .size 1)]] []] [],
    .branch (.binary .andThen (.var "exponent") (.call "number_overflows" [(.var "b"), (.var "begin"), (.var "i")])) [
    .earlyReturn (.num .u32 3)] [],
    .set (.local "kind") (.num .u32 2)] (.elseIf (.binary .eq (.var "c") (.num .u8 34)) [
    .addAssign (.local "i") (.num .size 1),
    .letMut "closed" (.boolean false),
    .annotatedLoop (.binary .lt (.var "i") (.var "end")) [(.binary .andThen (.binary .le (.var "i") (.var "end")) (.binary .le
      (.var "end") (.len "b")))] (.binary .sub (.var "end") (.var "i")) [
    .binding false "ch" none (.index "b" (.var "i")),
    .addAssign (.local "i") (.num .size 1),
    .branch (.binary .eq (.var "ch") (.num .u8 34)) [
    .set (.local "closed") (.boolean true),
    .breakLoop] [],
    .branch (.binary .eq (.var "ch") (.num .u8 92)) [
    .branch (.binary .eq (.var "i") (.var "end")) [
    .earlyReturn (.num .u32 4)] [],
    .binding false "escaped" none (.index "b" (.var "i")),
    .addAssign (.local "i") (.num .size 1),
    .branch (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .andThen (.binary .ne (.var
      "escaped") (.num .u8 110)) (.binary .ne (.var "escaped") (.num .u8 116))) (.binary .ne (.var "escaped") (.num .u8 34)))
      (.binary .ne (.var "escaped") (.num .u8 92))) (.binary .ne (.var "escaped") (.num .u8 96))) (.binary .ne (.var "escaped")
      (.num .u8 36))) [
    .earlyReturn (.num .u32 4)] []] []],
    .branch (.unary .not (.var "closed")) [
    .earlyReturn (.num .u32 5)] [],
    .set (.local "kind") (.num .u32 3)] (.elseIf (.binary .eq (.var "c") (.num .u8 96)) [
    .binding false "scratch_start" none (.field "s" "ntok"),
    .binding false "template" none (.call "template_end" [(.var "b"), (.var "i"), (.var "end"), (.var "scratch_start"), (.var "toks")]),
    .branch (.isNone (.var "template")) [
    .earlyReturn (.num .u32 6)] [],
    .set (.local "i") (.unwrap (.var "template")),
    .set (.local "kind") (.num .u32 4)] (.branch (.binary .eq (.var "c") (.num .u8 35)) [
    .addAssign (.local "i") (.num .size 1),
    .annotatedLoop (.binary .andThen (.binary .lt (.var "i") (.var "end")) (.call "hex" [(.index "b" (.var "i"))])) [(.binary
      .andThen (.binary .le (.var "i") (.var "end")) (.binary .le (.var "end") (.len "b")))] (.binary .sub (.var "end") (.var
      "i")) [
    .addAssign (.local "i") (.num .size 1)],
    .binding false "count" none (.binary .sub (.binary .sub (.var "i") (.var "begin")) (.num .size 1)),
    .branch (.unary .not (.group (.binary .andThen (.binary .andThen (.group (.binary .orElse (.binary .orElse (.binary .orElse
      (.binary .eq (.var "count") (.num .size 3)) (.binary .eq (.var "count") (.num .size 4))) (.binary .eq (.var "count") (.num
      .size 6))) (.binary .eq (.var "count") (.num .size 8)))) (.unary .not (.call "word" [(.call "at" [(.var "b"), (.var
      "i")])]))) (.binary .ne (.call "at" [(.var "b"), (.var "i")]) (.num .u8 45))))) [
    .earlyReturn (.num .u32 7)] [],
    .set (.local "kind") (.num .u32 5)] [
    .set (.local "kind") (.call "punct" [(.var "c"), (.conditional (.binary .lt (.binary .add (.var "i") (.num .size 1)) (.var
      "end")) (.index "b" (.binary .add (.var "i") (.num .size 1))) (.num .u8 0))]),
    .branch (.binary .eq (.var "kind") (.num .u32 0)) [
    .earlyReturn (.num .u32 7)] [],
    .addAssign (.local "i") (.conditional (.binary .le (.var "kind") (.num .u32 22)) (.num .size 2) (.num .size 1)),
    .branch (.binary .orElse (.binary .orElse (.binary .eq (.var "c") (.num .u8 40)) (.binary .eq (.var "c") (.num .u8 91)))
      (.binary .eq (.var "c") (.num .u8 123))) [
    .addAssign (.field "s" "depth") (.num .size 1)] [],
    .branch (.binary .andThen (.group (.binary .orElse (.binary .orElse (.binary .eq (.var "c") (.num .u8 41)) (.binary .eq (.var
      "c") (.num .u8 93))) (.binary .eq (.var "c") (.num .u8 125)))) (.binary .gt (.field "s" "depth") (.num .size 0))) [
    .subAssign (.field "s" "depth") (.num .size 1)] []])))),
    .branch (.binary .eq (.field "s" "seen") (.num .size 0)) [
    .set (.field "s" "first") (.var "kind")] [],
    .branch (.binary .eq (.field "s" "seen") (.num .size 1)) [
    .set (.field "s" "second") (.var "kind")] [],
    .addAssign (.field "s" "seen") (.num .size 1),
    .invoke "emit" [(.var "toks"), (.var "kind"), (.var "begin"), (.var "i"), (.binary .add (.binary .sub (.var "begin") (.field
      "s" "base")) (.num .size 1)), (.var "s")]],
    .result (.num .u32 0)] }

def scanLineText : String := "fn scan_line(b: []u8, end: size, start: size, inout s: State, inout toks: List<Token>, inout bad_col: u32) -> u32 {\nlet mut i = start\nwhile i < end invariant i <= end && end <= b.len() decreases end - i {\nlet c = b[i]\nif space(c) {\ni += 1\ncontinue\n}\nif c == 47 && at(b, i + 1) == 47 {\nbreak\n}\nlet begin = i\nbad_col = u32.try_from(begin - s.base + 1).unwrap()\nlet vendor = if c == 45 {\nvendor_end(b, i, end)\n} else {\ni\n}\nlet mut kind: u32 = 0\nif letter(c) || c == 95 || vendor > i {\ni = if vendor > i {\nvendor\n} else {\nident_end(b, i, end)\n}\nkind = 1\n} else if digit(c) {\nwhile i < end && digit(b[i]) invariant i <= end && end <= b.len() decreases end - i {\ni += 1\n}\nif i + 1 < end && b[i] == 46 && digit(b[i + 1]) {\ni += 1\nwhile i < end && digit(b[i]) invariant i <= end && end <= b.len() decreases end - i {\ni += 1\n}\n}\nlet mut exponent = false\nif i < end && (b[i] == 101 || b[i] == 69) {\nlet mut j = i + 1\nif j < end && (b[j] == 43 || b[j] == 45) {\nj += 1\n}\nif j < end && digit(b[j]) {\nexponent = true\ni = j + 1\nwhile i < end && digit(b[i]) invariant i <= end && end <= b.len() decreases end - i {\ni += 1\n}\n}\n}\nif exponent && number_overflows(b, begin, i) {\nreturn 3\n}\nkind = 2\n} else if c == 34 {\ni += 1\nlet mut closed = false\nwhile i < end invariant i <= end && end <= b.len() decreases end - i {\nlet ch = b[i]\ni += 1\nif ch == 34 {\nclosed = true\nbreak\n}\nif ch == 92 {\nif i == end {\nreturn 4\n}\nlet escaped = b[i]\ni += 1\nif escaped != 110 && escaped != 116 && escaped != 34 && escaped != 92 && escaped != 96 && escaped != 36 {\nreturn 4\n}\n}\n}\nif !closed {\nreturn 5\n}\nkind = 3\n} else if c == 96 {\nlet scratch_start = s.ntok\nlet template = template_end(b, i, end, scratch_start, toks)\nif template.is_none() {\nreturn 6\n}\ni = template.unwrap()\nkind = 4\n} else if c == 35 {\ni += 1\nwhile i < end && hex(b[i]) invariant i <= end && end <= b.len() decreases end - i {\ni += 1\n}\nlet count = i - begin - 1\nif !((count == 3 || count == 4 || count == 6 || count == 8) && !word(at(b, i)) && at(b, i) != 45) {\nreturn 7\n}\nkind = 5\n} else {\nkind = punct(c, if i + 1 < end {\nb[i + 1]\n} else {\n0\n})\nif kind == 0 {\nreturn 7\n}\ni += if kind <= 22 {\n2\n} else {\n1\n}\nif c == 40 || c == 91 || c == 123 {\ns.depth += 1\n}\nif (c == 41 || c == 93 || c == 125) && s.depth > 0 {\ns.depth -= 1\n}\n}\nif s.seen == 0 {\ns.first = kind\n}\nif s.seen == 1 {\ns.second = kind\n}\ns.seen += 1\nemit(toks, kind, begin, i, begin - s.base + 1, s)\n}\n0\n}"
theorem scan_line_roundTrip : scanLine.print = scanLineText := by cbv

def lexSpans : Function := {
  name := "lex_spans", params := [⟨"b", .bytes, false⟩, ⟨"n", .int .size, false⟩, ⟨"toks", .tokens, true⟩, ⟨"tok_cap", .int .size,
    false⟩, ⟨"refs", .list "Refusal", true⟩, ⟨"levels", .list "Level", true⟩, ⟨"saved", .list "Level", true⟩], result := (some
    (.named "LexOut")),
  body := [
    .assert_ (.binary .le (.var "n") (.num .size 16777214)),
    .assert_ (.binary .eq (.len "b") (.binary .add (.var "n") (.num .size 64))),
    .assert_ (.binary .andThen (.binary .ge (.len "toks") (.var "tok_cap")) (.binary .ge (.var "tok_cap") (.binary .add (.binary
      .mul (.var "n") (.num .size 2)) (.num .size 1)))),
    .assert_ (.binary .ge (.len "refs") (.num .size 20)),
    .assert_ (.binary .andThen (.binary .ge (.len "levels") (.num .size 5793)) (.binary .ge (.len "saved") (.num .size 5793))),
    .letMut "s" (.record "State" [("ntok", (.num .size 0), false), ("nref", (.num .size 0), false), ("depth", (.num .size 0),
      false), ("line", (.num .u32 0), false), ("base", (.num .size 0), false), ("seen", (.num .size 0), false), ("first", (.num
      .u32 0), false), ("second", (.num .u32 0), false)]),
    .binding true "count" (some (.int .size)) (.num .size 1),
    .set (.element "levels" (.num .size 0) "indent") (.num .size 0),
    .set (.element "levels" (.num .size 0) "attributes") (.boolean true),
    .letMut "consumed" (.var "n"),
    .annotatedLoop (.binary .lt (.field "s" "base") (.var "n")) [(.binary .andThen (.binary .le (.field "s" "base") (.var "n"))
      (.binary .le (.var "n") (.num .size 16777214))), (.binary .andThen (.binary .ge (.var "count") (.num .size 1)) (.binary .le
      (.var "count") (.num .size 5793)))] (.binary .sub (.var "n") (.field "s" "base")) [
    .addAssign (.field "s" "line") (.num .u32 1),
    .letMut "physical_end" (.field "s" "base"),
    .annotatedLoop (.binary .andThen (.binary .lt (.var "physical_end") (.var "n")) (.binary .ne (.index "b" (.var
      "physical_end")) (.num .u8 10))) [(.binary .andThen (.binary .le (.var "physical_end") (.var "n")) (.binary .le (.var "n")
      (.len "b")))] (.binary .sub (.var "n") (.var "physical_end")) [
    .addAssign (.local "physical_end") (.num .size 1)],
    .binding false "next" none (.conditional (.binary .lt (.var "physical_end") (.var "n")) (.binary .add (.var "physical_end")
      (.num .size 1)) (.var "n")),
    .binding false "end" none (.call "trimmed_end" [(.var "b"), (.field "s" "base"), (.var "physical_end")]),
    .letMut "pos" (.field "s" "base"),
    .letMut "tab" (.boolean false),
    .annotatedLoop (.binary .andThen (.binary .lt (.var "pos") (.var "end")) (.call "space" [(.index "b" (.var "pos"))]))
      [(.binary .andThen (.binary .le (.var "pos") (.var "end")) (.binary .le (.var "end") (.len "b")))] (.binary .sub (.var
      "end") (.var "pos")) [
    .branch (.binary .eq (.index "b" (.var "pos")) (.num .u8 9)) [
    .set (.local "tab") (.boolean true)] [],
    .addAssign (.local "pos") (.num .size 1)],
    .branch (.binary .orElse (.binary .eq (.var "pos") (.var "end")) (.binary .andThen (.binary .eq (.index "b" (.var "pos"))
      (.num .u8 47)) (.binary .eq (.call "at" [(.var "b"), (.binary .add (.var "pos") (.num .size 1))]) (.num .u8 47)))) [
    .set (.field "s" "base") (.var "next"),
    .continueLoop] [],
    .binding false "indent" none (.binary .sub (.var "pos") (.field "s" "base")),
    .branch (.binary .andThen (.binary .andThen (.binary .gt (.field "s" "depth") (.num .size 0)) (.binary .eq (.var "indent")
      (.num .size 0))) (.call "declaration" [(.var "b"), (.var "pos"), (.var "end")])) [
    .set (.field "s" "depth") (.num .size 0),
    .branch (.binary .andThen (.binary .eq (.field "s" "nref") (.num .size 0)) (.binary .gt (.field "s" "ntok") (.num .size 0))) [
    .binding false "last" none (.recordIndex "toks" (.binary .sub (.field "s" "ntok") (.num .size 1))),
    .set (.element "toks" (.field "s" "ntok") "start") (.field "last" "end"),
    .set (.element "toks" (.field "s" "ntok") "end") (.field "last" "end"),
    .set (.element "toks" (.field "s" "ntok") "line") (.field "last" "line"),
    .set (.element "toks" (.field "s" "ntok") "col_kind") (.binary .bitOr (.binary .shl (.binary .sub (.binary .add (.group
      (.binary .shr (.field "last" "col_kind") (.num .i53 8))) (.field "last" "end")) (.field "last" "start")) (.num .i53 8))
      (.num .u32 6)),
    .addAssign (.field "s" "ntok") (.num .size 1)] [
    .invoke "emit" [(.var "toks"), (.num .u32 6), (.field "s" "base"), (.field "s" "base"), (.num .size 1), (.var "s")]]] [],
    .binding false "saved_count" none (.var "count"),
    .binding false "saved_depth" none (.field "s" "depth"),
    .forRange "j" (.num .size 0) (.var "count") [
    .set (.element "saved" (.var "j") "indent") (.element "levels" (.var "j") "indent"),
    .set (.element "saved" (.var "j") "attributes") (.element "levels" (.var "j") "attributes")],
    .binding true "refusal" (some (.int .u32)) (.num .u32 0),
    .binding true "bad_col" (some (.int .u32)) (.num .u32 1),
    .branch (.binary .eq (.field "s" "depth") (.num .size 0)) [
    .elseIf (.var "tab") [
    .set (.local "refusal") (.num .u32 1)] (.elseIf (.binary .gt (.var "indent") (.element "levels" (.binary .sub (.var "count")
      (.num .size 1)) "indent")) [
    .set (.element "levels" (.var "count") "indent") (.var "indent"),
    .set (.element "levels" (.var "count") "attributes") (.boolean true),
    .addAssign (.local "count") (.num .size 1),
    .invoke "emit" [(.var "toks"), (.num .u32 7), (.field "s" "base"), (.field "s" "base"), (.num .size 1), (.var "s")]] (.branch
      (.binary .lt (.var "indent") (.element "levels" (.binary .sub (.var "count") (.num .size 1)) "indent")) [
    .binding true "popped" (some (.int .size)) (.num .size 0),
    .letMut "only_attributes" (.boolean false),
    .annotatedLoop (.binary .lt (.var "indent") (.element "levels" (.binary .sub (.var "count") (.num .size 1)) "indent"))
      [(.binary .andThen (.binary .andThen (.binary .ge (.var "count") (.num .size 1)) (.binary .le (.var "count") (.var
      "saved_count"))) (.binary .le (.var "saved_count") (.num .size 5793)))] (.var "count") [
    .set (.local "only_attributes") (.element "levels" (.binary .sub (.var "count") (.num .size 1)) "attributes"),
    .subAssign (.local "count") (.num .size 1),
    .addAssign (.local "popped") (.num .size 1)],
    .branch (.binary .andThen (.binary .andThen (.binary .eq (.var "popped") (.num .size 1)) (.binary .gt (.var "indent")
      (.element "levels" (.binary .sub (.var "count") (.num .size 1)) "indent"))) (.var "only_attributes")) [
    .set (.element "levels" (.var "count") "indent") (.var "indent"),
    .set (.element "levels" (.var "count") "attributes") (.boolean true),
    .addAssign (.local "count") (.num .size 1)] [
    .forRange "j" (.num .size 0) (.var "popped") [
    .invoke "emit" [(.var "toks"), (.num .u32 8), (.field "s" "base"), (.field "s" "base"), (.num .size 1), (.var "s")]],
    .forRange "j" (.num .size 0) (.var "count") [
    .set (.element "levels" (.var "j") "attributes") (.boolean false)],
    .branch (.binary .ne (.var "indent") (.element "levels" (.binary .sub (.var "count") (.num .size 1)) "indent")) [
    .set (.local "refusal") (.num .u32 2)] []]] []))] [],
    .set (.field "s" "seen") (.num .size 0),
    .set (.field "s" "first") (.num .u32 0),
    .set (.field "s" "second") (.num .u32 0),
    .branch (.binary .eq (.var "refusal") (.num .u32 0)) [
    .set (.local "refusal") (.call "scan_line" [(.var "b"), (.var "end"), (.var "pos"), (.var "s"), (.var "toks"), (.var "bad_col")])] [],
    .branch (.binary .ne (.var "refusal") (.num .u32 0)) [
    .set (.local "count") (.var "saved_count"),
    .forRange "j" (.num .size 0) (.var "count") [
    .set (.element "levels" (.var "j") "indent") (.element "saved" (.var "j") "indent"),
    .set (.element "levels" (.var "j") "attributes") (.element "saved" (.var "j") "attributes")],
    .set (.field "s" "depth") (.conditional (.binary .gt (.field "s" "seen") (.num .size 0)) (.num .size 0) (.var "saved_depth")),
    .set (.element "refs" (.field "s" "nref") "id") (.var "refusal"),
    .set (.element "refs" (.field "s" "nref") "line") (.field "s" "line"),
    .set (.element "refs" (.field "s" "nref") "col") (.var "bad_col"),
    .addAssign (.field "s" "nref") (.num .size 1),
    .branch (.binary .eq (.field "s" "nref") (.num .size 20)) [
    .set (.local "consumed") (.var "next"),
    .breakLoop] []] [
    .branch (.binary .orElse (.binary .ne (.field "s" "first") (.num .u32 1)) (.binary .ne (.field "s" "second") (.num .u32 33))) [
    .forRange "j" (.num .size 0) (.var "count") [
    .set (.element "levels" (.var "j") "attributes") (.boolean false)]] [],
    .branch (.binary .eq (.field "s" "depth") (.num .size 0)) [
    .invoke "emit" [(.var "toks"), (.num .u32 6), (.var "end"), (.var "end"), (.binary .add (.binary .sub (.var "end") (.field "s"
      "base")) (.num .size 1)), (.var "s")]] []],
    .set (.field "s" "base") (.var "next")],
    .branch (.binary .eq (.field "s" "nref") (.num .size 0)) [
    .addAssign (.field "s" "line") (.num .u32 1),
    .forRange "j" (.num .size 1) (.var "count") [
    .invoke "emit" [(.var "toks"), (.num .u32 8), (.var "n"), (.var "n"), (.num .size 1), (.var "s")]],
    .invoke "emit" [(.var "toks"), (.num .u32 9), (.var "n"), (.var "n"), (.num .size 1), (.var "s")]] [],
    .result (.record "LexOut" [("ntok", (.conditional (.binary .eq (.field "s" "nref") (.num .size 0)) (.field "s" "ntok") (.num
      .size 0)), false), ("nref", (.field "s" "nref"), false), ("consumed", (.var "consumed"), true)])], public_ := true, effects
      := ["trap"] }

def lexSpansText : String := "pub fn lex_spans(b: []u8, n: size, inout toks: List<Token>, tok_cap: size, inout refs: List<Refusal>, inout levels: List<Level>, inout saved: List<Level>) -> LexOut ! {trap} {\nassert n <= 16777214\nassert b.len() == n + 64\nassert toks.len() >= tok_cap && tok_cap >= n * 2 + 1\nassert refs.len() >= 20\nassert levels.len() >= 5793 && saved.len() >= 5793\nlet mut s = State {ntok: 0, nref: 0, depth: 0, line: 0, base: 0, seen: 0, first: 0, second: 0}\nlet mut count: size = 1\nlevels[0].indent = 0\nlevels[0].attributes = true\nlet mut consumed = n\nwhile s.base < n invariant s.base <= n && n <= 16777214 invariant count >= 1 && count <= 5793 decreases n - s.base {\ns.line += 1\nlet mut physical_end = s.base\nwhile physical_end < n && b[physical_end] != 10 invariant physical_end <= n && n <= b.len() decreases n - physical_end {\nphysical_end += 1\n}\nlet next = if physical_end < n {\nphysical_end + 1\n} else {\nn\n}\nlet end = trimmed_end(b, s.base, physical_end)\nlet mut pos = s.base\nlet mut tab = false\nwhile pos < end && space(b[pos]) invariant pos <= end && end <= b.len() decreases end - pos {\nif b[pos] == 9 {\ntab = true\n}\npos += 1\n}\nif pos == end || b[pos] == 47 && at(b, pos + 1) == 47 {\ns.base = next\ncontinue\n}\nlet indent = pos - s.base\nif s.depth > 0 && indent == 0 && declaration(b, pos, end) {\ns.depth = 0\nif s.nref == 0 && s.ntok > 0 {\nlet last = toks[s.ntok - 1]\ntoks[s.ntok].start = last.end\ntoks[s.ntok].end = last.end\ntoks[s.ntok].line = last.line\ntoks[s.ntok].col_kind = (last.col_kind >> 8) + last.end - last.start << 8 | 6\ns.ntok += 1\n} else {\nemit(toks, 6, s.base, s.base, 1, s)\n}\n}\nlet saved_count = count\nlet saved_depth = s.depth\nfor j in 0..count {\nsaved[j].indent = levels[j].indent\nsaved[j].attributes = levels[j].attributes\n}\nlet mut refusal: u32 = 0\nlet mut bad_col: u32 = 1\nif s.depth == 0 {\nif tab {\nrefusal = 1\n} else if indent > levels[count - 1].indent {\nlevels[count].indent = indent\nlevels[count].attributes = true\ncount += 1\nemit(toks, 7, s.base, s.base, 1, s)\n} else if indent < levels[count - 1].indent {\nlet mut popped: size = 0\nlet mut only_attributes = false\nwhile indent < levels[count - 1].indent invariant count >= 1 && count <= saved_count && saved_count <= 5793 decreases count {\nonly_attributes = levels[count - 1].attributes\ncount -= 1\npopped += 1\n}\nif popped == 1 && indent > levels[count - 1].indent && only_attributes {\nlevels[count].indent = indent\nlevels[count].attributes = true\ncount += 1\n} else {\nfor j in 0..popped {\nemit(toks, 8, s.base, s.base, 1, s)\n}\nfor j in 0..count {\nlevels[j].attributes = false\n}\nif indent != levels[count - 1].indent {\nrefusal = 2\n}\n}\n}\n}\ns.seen = 0\ns.first = 0\ns.second = 0\nif refusal == 0 {\nrefusal = scan_line(b, end, pos, s, toks, bad_col)\n}\nif refusal != 0 {\ncount = saved_count\nfor j in 0..count {\nlevels[j].indent = saved[j].indent\nlevels[j].attributes = saved[j].attributes\n}\ns.depth = if s.seen > 0 {\n0\n} else {\nsaved_depth\n}\nrefs[s.nref].id = refusal\nrefs[s.nref].line = s.line\nrefs[s.nref].col = bad_col\ns.nref += 1\nif s.nref == 20 {\nconsumed = next\nbreak\n}\n} else {\nif s.first != 1 || s.second != 33 {\nfor j in 0..count {\nlevels[j].attributes = false\n}\n}\nif s.depth == 0 {\nemit(toks, 6, end, end, end - s.base + 1, s)\n}\n}\ns.base = next\n}\nif s.nref == 0 {\ns.line += 1\nfor j in 1..count {\nemit(toks, 8, n, n, 1, s)\n}\nemit(toks, 9, n, n, 1, s)\n}\nLexOut {ntok: if s.nref == 0 {\ns.ntok\n} else {\n0\n}, nref: s.nref, consumed}\n}"
theorem lex_spans_roundTrip : lexSpans.print = lexSpansText := by cbv

def refusalDecl : RecordDecl := ⟨"Refusal", true, ["Eq","Clone","Debug"], [("id", .int .u32), ("line", .int .u32), ("col", .int .u32)]⟩
def refusalDeclText : String := "#[derive(Eq, Clone, Debug)]\npub value type Refusal = {\nid: u32,\nline: u32,\ncol: u32,\n}"
theorem refusalDecl_roundTrip : refusalDecl.print = refusalDeclText := rfl

def levelDecl : RecordDecl := ⟨"Level", true, ["Eq","Clone","Debug"], [("indent", .int .size), ("attributes", .bool)]⟩
def levelDeclText : String := "#[derive(Eq, Clone, Debug)]\npub value type Level = {\nindent: size,\nattributes: bool,\n}"
theorem levelDecl_roundTrip : levelDecl.print = levelDeclText := rfl

def lexOutDecl : RecordDecl := ⟨"LexOut", true, ["Eq","Clone","Debug"], [("ntok", .int .size), ("nref", .int .size), ("consumed",
  .int .size)]⟩
def lexOutDeclText : String := "#[derive(Eq, Clone, Debug)]\npub value type LexOut = {\nntok: size,\nnref: size,\nconsumed: size,\n}"
theorem lexOutDecl_roundTrip : lexOutDecl.print = lexOutDeclText := rfl

end S6.Pilot
