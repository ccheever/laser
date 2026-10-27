import S6.SurfaceScalarPaths
import S6.SurfaceIdent

-- @ref LLP 0002.003#4-sequence-gates-and-cost — exact paths for the pure identifier predicates under callee readonly parameters.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

variable {p : Surface.Program} {scope : Scope} {n : Nat}

theorem letter_expression_path (small : n < 256)
    (read : machineRead scope.context scope.loans "c" = .ok (Val.nat .u8 n)) :
    ExprPath ls p letterExpr scope (.bool (letterByte n)) scope := by
  have a := ExprPath.nat_binary (layouts := ls) (p := p) (op := .ge) (ExprPath.var read) (ExprPath.num (n := 65) (by decide)) rfl rfl small (by decide) rfl
  have b := ExprPath.nat_binary (layouts := ls) (p := p) (op := .le) (ExprPath.var read) (ExprPath.num (n := 90) (by decide)) rfl rfl small (by decide) rfl
  have c := ExprPath.nat_binary (layouts := ls) (p := p) (op := .ge) (ExprPath.var read) (ExprPath.num (n := 97) (by decide)) rfl rfl small (by decide) rfl
  have d := ExprPath.nat_binary (layouts := ls) (p := p) (op := .le) (ExprPath.var read) (ExprPath.num (n := 122) (by decide)) rfl rfl small (by decide) rfl
  exact ExprPath.orElse (ExprPath.andThen a b) (ExprPath.andThen c d)

theorem digit_expression_path (small : n < 256)
    (read : machineRead scope.context scope.loans "c" = .ok (Val.nat .u8 n)) :
    ExprPath ls p digitExpr scope (.bool (digitByte n)) scope := by
  have a := ExprPath.nat_binary (layouts := ls) (p := p) (op := .ge) (ExprPath.var read) (ExprPath.num (n := 48) (by decide)) rfl rfl small (by decide) rfl
  have b := ExprPath.nat_binary (layouts := ls) (p := p) (op := .le) (ExprPath.var read) (ExprPath.num (n := 57) (by decide)) rfl rfl small (by decide) rfl
  exact ExprPath.andThen a b

theorem letter_call_path (lookup : p.find? (·.name == "letter") = some letter)
    (small : n < 256) (arg : ExprPath ls p actual scope (Val.nat .u8 n) scope) :
    ExprPath ls p (.call "letter" [actual]) scope (.bool (letterByte n)) scope := by
  exact ExprPath.callScalar (fn := letter) lookup rfl arg
    (BodyPath.result (letter_expression_path small (by rfl))) rfl

theorem digit_call_path (lookup : p.find? (·.name == "digit") = some digit)
    (small : n < 256) (arg : ExprPath ls p actual scope (Val.nat .u8 n) scope) :
    ExprPath ls p (.call "digit" [actual]) scope (.bool (digitByte n)) scope := by
  exact ExprPath.callScalar (fn := digit) lookup rfl arg
    (BodyPath.result (digit_expression_path small (by rfl))) rfl

theorem word_expression_path
    (letterLookup : p.find? (·.name == "letter") = some letter)
    (digitLookup : p.find? (·.name == "digit") = some digit)
    (small : n < 256) (read : machineRead scope.context scope.loans "c" = .ok (Val.nat .u8 n)) :
    ExprPath ls p wordExpr scope (.bool (wordByte n)) scope := by
  have letter := letter_call_path (ls := ls) letterLookup small (ExprPath.var read)
  have digit := digit_call_path (ls := ls) digitLookup small (ExprPath.var read)
  have under := ExprPath.nat_binary (layouts := ls) (p := p) (op := .eq) (ExprPath.var read) (ExprPath.num (n := 95) (by decide))
    rfl rfl small (by decide) rfl
  exact ExprPath.orElse (ExprPath.orElse letter digit) under

theorem word_call_path
    (wordLookup : p.find? (·.name == "word") = some word)
    (letterLookup : p.find? (·.name == "letter") = some letter)
    (digitLookup : p.find? (·.name == "digit") = some digit)
    (small : n < 256) (arg : ExprPath ls p actual scope (Val.nat .u8 n) scope) :
    ExprPath ls p (.call "word" [actual]) scope (.bool (wordByte n)) scope := by
  exact ExprPath.callScalar (fn := word) wordLookup rfl arg
    (BodyPath.result (word_expression_path letterLookup digitLookup small (by rfl))) rfl

end S6.Pilot
