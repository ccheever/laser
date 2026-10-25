import Validator.Showcase.LexerCore.ScanSyntax

/-!
[observed] Kernel-checked scalar-prefix certificates extracted from the frozen
constructor tree. Each code/lookup equality is proved by reflexivity.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — small checked reductions avoid expanding the entire function in every proof.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
def readPrefixCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.assign "$index3" (Expr.local "i@1393"))
    (Stmt.guard
      (Expr.binary
        (BinOp.lt)
        (Signedness.unsigned)
        (Expr.local "$index3")
        (Expr.len "b"))
      { file := "lexer.lsr", line := 63, column := 13, inlineFrames := [] }
      "E_INDEX_OUT_OF_RANGE"))
  (Stmt.seq
    (Stmt.load
      "$loadField4"
      "b"
      (Expr.local "$index3")
      "value"
      (Check.guard
        { file := "lexer.lsr", line := 63, column := 13, inlineFrames := [] }
        "E_INDEX_OUT_OF_RANGE"))
    (Stmt.seq
      (Stmt.assign
        "$initializer5"
        (Expr.local "$loadField4"))
      (Stmt.assign "c@1484" (Expr.local "$initializer5"))))
def whitespaceBranchCode : Stmt :=
Stmt.ite
  (Stmt.seq
    (Stmt.seq
      (Stmt.assign
        "$eagerPredicateArgument6"
        (Expr.local "c@1484"))
      (Stmt.seq
        (Stmt.fact
          { name := "eager predicate expansion: 30d5dc1557a6",
            proposition := Expr.lit (Value.bool true),
            origin := Origin.source,
            site := { file := "scan.lsr",
                      line := 20,
                      column := 4,
                      inlineFrames := ["space at ⟨\"lexer.lsr\", 64, 8, []⟩"] } })
        (Stmt.assign
          "$equalityLeft7"
          (Expr.local "$eagerPredicateArgument6"))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.assign
          "$equalityRight8"
          (Expr.lit
            (Value.bits (Width.w8) 0x20#8)))
        (Stmt.assign
          "$shortCircuitLeft9"
          (Expr.andThen
            (Expr.lit (Value.bool true))
            (Expr.binary
              (BinOp.eq)
              (Signedness.unsigned)
              (Expr.local "$equalityLeft7")
              (Expr.local "$equalityRight8")))))
      (Stmt.seq
        (Stmt.assign
          "$shortCircuitResult10"
          (Expr.local "$shortCircuitLeft9"))
        (Stmt.ite
          (Stmt.skip)
          (Expr.local "$shortCircuitLeft9")
          (Stmt.skip)
          (Stmt.seq
            (Stmt.assign
              "$equalityLeft11"
              (Expr.local "$eagerPredicateArgument6"))
            (Stmt.seq
              (Stmt.assign
                "$equalityRight12"
                (Expr.lit
                  (Value.bits (Width.w8) 0x09#8)))
              (Stmt.assign
                "$shortCircuitResult10"
                (Expr.andThen
                  (Expr.lit (Value.bool true))
                  (Expr.binary
                    (BinOp.eq)
                    (Signedness.unsigned)
                    (Expr.local "$equalityLeft11")
                    (Expr.local "$equalityRight12"))))))))))
  (Expr.local "$shortCircuitResult10")
  (Stmt.seq
    (Stmt.seq
      (Stmt.assign "$compoundPlace13" (Expr.local "i@1393"))
      (Stmt.assign
        "$assignmentRhs14"
        (Expr.lit
          (Value.bits (Width.w64) 0x0000000000000001#64))))
    (Stmt.seq
      (Stmt.guard
        (Expr.safe
          (BinOp.add)
          (Signedness.unsigned)
          (Expr.local "$compoundPlace13")
          (Expr.local "$assignmentRhs14")
          0
          9007199254740991)
        { file := "lexer.lsr", line := 65, column := 7, inlineFrames := [] }
        "E_OVERFLOW")
      (Stmt.seq
        (Stmt.assign
          "i@1393"
          (Expr.binary
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "$compoundPlace13")
            (Expr.local "$assignmentRhs14")))
        (Stmt.continueLoop))))
  (Stmt.skip)
theorem readPrefix_code : (match body with | .seq (.seq (.seq p _) _) _ => p | _ => .skip) = readPrefixCode := rfl
theorem whitespaceBranch_code : (match body with | .seq (.seq (.seq _ (.seq (.seq w _) _)) _) _ => w | _ => .skip) = whitespaceBranchCode := rfl
theorem scan_params : LaserFragment.fn_934.params.flatMap paramNames =
["end@1289", "start@1300", "s@1319.ntok", "s@1319.nref", "s@1319.depth", "s@1319.line", "s@1319.base", "s@1319.seen",
 "s@1319.first", "s@1319.second", "bad_col@1360"]
:= rfl
theorem scan_decl_index3
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$index3")) =
some { name := "$index3", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$index3" }
:= rfl
theorem scan_decl_loadField4
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$loadField4")) =
some { name := "$loadField4", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$loadField4" }
:= rfl
theorem scan_decl_initializer5
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$initializer5")) =
some { name := "$initializer5", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$initializer5" }
:= rfl
theorem scan_decl_c_1484
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "c@1484")) =
some { name := "c@1484", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "c@1484" }
:= rfl
theorem scan_decl_eagerPredicateArgument6
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$eagerPredicateArgument6")) =
some { name := "$eagerPredicateArgument6", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$eagerPredicateArgument6" }
:= rfl
theorem scan_decl_equalityLeft7
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft7")) =
some { name := "$equalityLeft7", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft7" }
:= rfl
theorem scan_decl_equalityRight8
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight8")) =
some { name := "$equalityRight8", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight8" }
:= rfl
theorem scan_decl_shortCircuitLeft9
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft9")) =
some { name := "$shortCircuitLeft9", ty := Ty.bool, root := "$shortCircuitLeft9" }
:= rfl
theorem scan_decl_shortCircuitResult10
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult10")) =
some { name := "$shortCircuitResult10", ty := Ty.bool, root := "$shortCircuitResult10" }
:= rfl
theorem scan_decl_equalityLeft11
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft11")) =
some { name := "$equalityLeft11", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft11" }
:= rfl
theorem scan_decl_equalityRight12
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight12")) =
some { name := "$equalityRight12", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight12" }
:= rfl
theorem scan_decl_compoundPlace13
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$compoundPlace13")) =
some { name := "$compoundPlace13", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$compoundPlace13" }
:= rfl
theorem scan_decl_assignmentRhs14
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$assignmentRhs14")) =
some { name := "$assignmentRhs14", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$assignmentRhs14" }
:= rfl
theorem scan_decl_i_1393
 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "i@1393")) =
some { name := "i@1393", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "i@1393" }
:= rfl

/-- A scalar certificate only needs declarations that its path can write. -/
def PrefixDeclarations (locals : List Local) : Prop :=
  (locals.find? (fun d => decide (d.name = "$index3")) =  some { name := "$index3", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$index3" }) ∧
  (locals.find? (fun d => decide (d.name = "$loadField4")) =  some { name := "$loadField4", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$loadField4" }) ∧
  (locals.find? (fun d => decide (d.name = "$initializer5")) =  some { name := "$initializer5", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$initializer5" }) ∧
  (locals.find? (fun d => decide (d.name = "c@1484")) =  some { name := "c@1484", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "c@1484" }) ∧
  (locals.find? (fun d => decide (d.name = "$eagerPredicateArgument6")) =  some { name := "$eagerPredicateArgument6", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$eagerPredicateArgument6" }) ∧
  (locals.find? (fun d => decide (d.name = "$equalityLeft7")) =  some { name := "$equalityLeft7", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft7" }) ∧
  (locals.find? (fun d => decide (d.name = "$equalityRight8")) =  some { name := "$equalityRight8", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight8" }) ∧
  (locals.find? (fun d => decide (d.name = "$shortCircuitLeft9")) =  some { name := "$shortCircuitLeft9", ty := Ty.bool, root := "$shortCircuitLeft9" }) ∧
  (locals.find? (fun d => decide (d.name = "$shortCircuitResult10")) =  some { name := "$shortCircuitResult10", ty := Ty.bool, root := "$shortCircuitResult10" }) ∧
  (locals.find? (fun d => decide (d.name = "$equalityLeft11")) =  some { name := "$equalityLeft11", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityLeft11" }) ∧
  (locals.find? (fun d => decide (d.name = "$equalityRight12")) =  some { name := "$equalityRight12", ty := Ty.int (Width.w8) (Signedness.unsigned) (SourceKind.machine), root := "$equalityRight12" }) ∧
  (locals.find? (fun d => decide (d.name = "$compoundPlace13")) =  some { name := "$compoundPlace13", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$compoundPlace13" }) ∧
  (locals.find? (fun d => decide (d.name = "$assignmentRhs14")) =  some { name := "$assignmentRhs14", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "$assignmentRhs14" }) ∧
  (locals.find? (fun d => decide (d.name = "i@1393")) =  some { name := "i@1393", ty := Ty.int (Width.w64) (Signedness.unsigned) (SourceKind.size), root := "i@1393" })

theorem frozen_prefix_declarations : PrefixDeclarations LaserFragment.fn_934.locals :=
  ⟨scan_decl_index3,scan_decl_loadField4,scan_decl_initializer5,scan_decl_c_1484,scan_decl_eagerPredicateArgument6,scan_decl_equalityLeft7,scan_decl_equalityRight8,scan_decl_shortCircuitLeft9,scan_decl_shortCircuitResult10,scan_decl_equalityLeft11,scan_decl_equalityRight12,scan_decl_compoundPlace13,scan_decl_assignmentRhs14,scan_decl_i_1393⟩

def scanReadonly : List Name :=
  ["end@1289", "start@1300", "s@1319.ntok", "s@1319.nref", "s@1319.depth", "s@1319.line",
   "s@1319.base", "s@1319.seen", "s@1319.first", "s@1319.second", "bad_col@1360"]

theorem scan_readonly : LaserFragment.fn_934.params.flatMap paramNames = scanReadonly := rfl

end Validator.Showcase.FragmentV1.Lexer.Scan
