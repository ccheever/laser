import Validator.Showcase.LexerLeaf.Scanners.ReadExec
import Validator.Showcase.FragmentV1Rules.AllocLoops
import Validator.Showcase.FragmentV1Rules.LoopSteps
import Validator.Showcase.FragmentV1Rules.Arithmetic
import Validator.Showcase.FragmentV1Rules.Clauses
import Validator.Showcase.FragmentV1Rules.ControlEval

/-!
[inferred] Small equation certificates for the exact frozen identifier scanner.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — decomposition leaves frozen IR unchanged.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def identInitCode : Stmt := (.seq (.assign "$initializer0" (.local "start@811"))
 (.assign "i@857" (.local "$initializer0")))

def identPrepCode : Stmt := (.seq (.seq (.assign "$lhs1" (.local "i@857"))
 (.assign "$rhs2" (.local "limit@824")))
 (.seq (.assign "$shortCircuitLeft3" (.binary .lt .unsigned (.local "$lhs1") (.local "$rhs2")))
 (.seq (.assign "$shortCircuitResult4" (.local "$shortCircuitLeft3"))
 (.ite .skip (.local "$shortCircuitLeft3") (.seq (.seq (.seq (.seq (.assign "$index5" (.local "i@857"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index5") (.len "b")) ⟨"scan.lsr", 41, 28, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField6" "b" (.local "$index5") "value" (.guard ⟨"scan.lsr", 41, 28, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$eagerPredicateArgument7" (.local "$loadField6"))
 (.seq (.fact ⟨"eager predicate expansion: b0abd71ed059", (.lit (.bool true)), .source, ⟨"scan.lsr", 25, 4, ["word at ⟨\"scan.lsr\", 41, 23, []⟩"]⟩⟩)
 (.assign "$eagerPredicateArgument8" (.local "$eagerPredicateArgument7")))))
 (.seq (.seq (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)), .source, ⟨"scan.lsr", 5, 4, ["word at ⟨\"scan.lsr\", 41, 23, []⟩", "letter at ⟨\"scan.lsr\", 26, 3, [\"word at ⟨\\\"scan.lsr\\\", 41, 23, []⟩\"]⟩"]⟩⟩)
 (.seq (.assign "$lhs9" (.local "$eagerPredicateArgument8"))
 (.assign "$rhs10" (.lit (.bits .w8 65)))))
 (.seq (.assign "$shortCircuitLeft11" (.binary .ge .unsigned (.local "$lhs9") (.local "$rhs10")))
 (.seq (.assign "$shortCircuitResult12" (.local "$shortCircuitLeft11"))
 (.ite .skip (.local "$shortCircuitLeft11") (.seq (.assign "$lhs13" (.local "$eagerPredicateArgument8"))
 (.seq (.assign "$rhs14" (.lit (.bits .w8 90)))
 (.assign "$shortCircuitResult12" (.binary .le .unsigned (.local "$lhs13") (.local "$rhs14"))))) .skip)))))
 (.seq (.seq (.seq (.assign "$shortCircuitLeft15" (.local "$shortCircuitResult12"))
 (.seq (.assign "$shortCircuitResult16" (.local "$shortCircuitLeft15"))
 (.ite .skip (.local "$shortCircuitLeft15") .skip (.seq (.seq (.assign "$lhs17" (.local "$eagerPredicateArgument8"))
 (.seq (.assign "$rhs18" (.lit (.bits .w8 97)))
 (.assign "$shortCircuitLeft19" (.binary .ge .unsigned (.local "$lhs17") (.local "$rhs18")))))
 (.seq (.assign "$shortCircuitResult20" (.local "$shortCircuitLeft19"))
 (.seq (.ite .skip (.local "$shortCircuitLeft19") (.seq (.assign "$lhs21" (.local "$eagerPredicateArgument8"))
 (.seq (.assign "$rhs22" (.lit (.bits .w8 122)))
 (.assign "$shortCircuitResult20" (.binary .le .unsigned (.local "$lhs21") (.local "$rhs22"))))) .skip)
 (.assign "$shortCircuitResult16" (.local "$shortCircuitResult20"))))))))
 (.seq (.assign "$shortCircuitLeft23" (.local "$shortCircuitResult16"))
 (.seq (.assign "$shortCircuitResult24" (.local "$shortCircuitLeft23"))
 (.ite .skip (.local "$shortCircuitLeft23") .skip (.seq (.seq (.seq (.assign "$eagerPredicateArgument25" (.local "$eagerPredicateArgument7"))
 (.fact ⟨"eager predicate expansion: 3b963f8c22a5", (.lit (.bool true)), .source, ⟨"scan.lsr", 10, 4, ["word at ⟨\"scan.lsr\", 41, 23, []⟩", "digit at ⟨\"scan.lsr\", 26, 16, [\"word at ⟨\\\"scan.lsr\\\", 41, 23, []⟩\"]⟩"]⟩⟩))
 (.seq (.assign "$lhs26" (.local "$eagerPredicateArgument25"))
 (.assign "$rhs27" (.lit (.bits .w8 48)))))
 (.seq (.seq (.assign "$shortCircuitLeft28" (.binary .ge .unsigned (.local "$lhs26") (.local "$rhs27")))
 (.assign "$shortCircuitResult29" (.local "$shortCircuitLeft28")))
 (.seq (.ite .skip (.local "$shortCircuitLeft28") (.seq (.assign "$lhs30" (.local "$eagerPredicateArgument25"))
 (.seq (.assign "$rhs31" (.lit (.bits .w8 57)))
 (.assign "$shortCircuitResult29" (.binary .le .unsigned (.local "$lhs30") (.local "$rhs31"))))) .skip)
 (.assign "$shortCircuitResult24" (.local "$shortCircuitResult29")))))))))
 (.seq (.seq (.assign "$shortCircuitLeft32" (.local "$shortCircuitResult24"))
 (.seq (.assign "$shortCircuitResult33" (.local "$shortCircuitLeft32"))
 (.ite .skip (.local "$shortCircuitLeft32") .skip (.seq (.assign "$equalityLeft34" (.local "$eagerPredicateArgument7"))
 (.seq (.assign "$equalityRight35" (.lit (.bits .w8 95)))
 (.assign "$shortCircuitResult33" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft34") (.local "$equalityRight35")))))))))
 (.seq (.seq (.assign "$shortCircuitLeft36" (.local "$shortCircuitResult33"))
 (.assign "$shortCircuitResult37" (.local "$shortCircuitLeft36")))
 (.seq (.ite .skip (.local "$shortCircuitLeft36") .skip (.seq (.seq (.seq (.assign "$index38" (.local "i@857"))
 (.guard (.binary .lt .unsigned (.local "$index38") (.len "b")) ⟨"scan.lsr", 41, 37, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.load "$loadField39" "b" (.local "$index38") "value" (.guard ⟨"scan.lsr", 41, 37, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$equalityLeft40" (.local "$loadField39"))))
 (.seq (.seq (.assign "$equalityRight41" (.lit (.bits .w8 45)))
 (.assign "$shortCircuitLeft42" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft40") (.local "$equalityRight41")))))
 (.seq (.assign "$shortCircuitResult43" (.local "$shortCircuitLeft42"))
 (.seq (.ite .skip (.local "$shortCircuitLeft42") (.seq (.seq (.seq (.seq (.assign "$lhs44" (.local "i@857"))
 (.assign "$rhs45" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .unsigned (.local "$lhs44") (.local "$rhs45") (0) (9007199254740991)) ⟨"scan.lsr", 41, 64, []⟩ "E_OVERFLOW")
 (.assign "$callArgument46" (.binary .add .unsigned (.local "$lhs44") (.local "$rhs45")))))
 (.seq (.seq (.call ["$callResult47"] "at" [(.buffer "b"), (.value (.local "$callArgument46"))] ⟨"scan.lsr", 41, 58, []⟩)
 (.assign "$eagerPredicateArgument48" (.local "$callResult47")))
 (.seq (.fact ⟨"eager predicate expansion: a3fc2b4958a8", (.lit (.bool true)), .source, ⟨"scan.lsr", 5, 4, ["letter at ⟨\"scan.lsr\", 41, 51, []⟩"]⟩⟩)
 (.assign "$lhs49" (.local "$eagerPredicateArgument48")))))
 (.seq (.seq (.seq (.assign "$rhs50" (.lit (.bits .w8 65)))
 (.assign "$shortCircuitLeft51" (.binary .ge .unsigned (.local "$lhs49") (.local "$rhs50"))))
 (.seq (.assign "$shortCircuitResult52" (.local "$shortCircuitLeft51"))
 (.ite .skip (.local "$shortCircuitLeft51") (.seq (.assign "$lhs53" (.local "$eagerPredicateArgument48"))
 (.seq (.assign "$rhs54" (.lit (.bits .w8 90)))
 (.assign "$shortCircuitResult52" (.binary .le .unsigned (.local "$lhs53") (.local "$rhs54"))))) .skip)))
 (.seq (.seq (.assign "$shortCircuitLeft55" (.local "$shortCircuitResult52"))
 (.assign "$shortCircuitResult56" (.local "$shortCircuitLeft55")))
 (.seq (.ite .skip (.local "$shortCircuitLeft55") .skip (.seq (.seq (.assign "$lhs57" (.local "$eagerPredicateArgument48"))
 (.seq (.assign "$rhs58" (.lit (.bits .w8 97)))
 (.assign "$shortCircuitLeft59" (.binary .ge .unsigned (.local "$lhs57") (.local "$rhs58")))))
 (.seq (.assign "$shortCircuitResult60" (.local "$shortCircuitLeft59"))
 (.seq (.ite .skip (.local "$shortCircuitLeft59") (.seq (.assign "$lhs61" (.local "$eagerPredicateArgument48"))
 (.seq (.assign "$rhs62" (.lit (.bits .w8 122)))
 (.assign "$shortCircuitResult60" (.binary .le .unsigned (.local "$lhs61") (.local "$rhs62"))))) .skip)
 (.assign "$shortCircuitResult56" (.local "$shortCircuitResult60"))))))
 (.assign "$shortCircuitResult43" (.local "$shortCircuitResult56")))))) .skip)
 (.assign "$shortCircuitResult37" (.local "$shortCircuitResult43")))))))
 (.assign "$shortCircuitResult4" (.local "$shortCircuitResult37"))))))) .skip))))

def identCondCode : Expr := (.local "$shortCircuitResult4")

def identAnnCode : LoopAnn := ⟨"while@869", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@857") (.local "limit@824"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"scan.lsr", 41, 73, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@857") (.local "limit@824")) (.binary .le .unsigned (.local "limit@824") (.len "b"))), ⟨"scan.lsr", 41, 73, []⟩⟩], (.binary .sub .unsigned (.local "limit@824") (.local "i@857")), ⟨"scan.lsr", 41, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "limit@824") (.local "i@857") (0) (9007199254740991))), ⟨"scan.lsr", 41, 114, []⟩⟩], [], []⟩

def identBodyCode : Stmt := (.seq (.seq (.assign "$compoundPlace63" (.local "i@857"))
 (.assign "$assignmentRhs64" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace63") (.local "$assignmentRhs64") (0) (9007199254740991)) ⟨"scan.lsr", 42, 5, []⟩ "E_OVERFLOW")
 (.assign "i@857" (.binary .add .unsigned (.local "$compoundPlace63") (.local "$assignmentRhs64")))))

def identAfterCode : Stmt := (.ret [(.local "i@857")])

def identLoopCode : Stmt := .while identPrepCode identCondCode identAnnCode identBodyCode

theorem ident_code : LaserFragment.fn_945.body = .seq identInitCode (.seq identLoopCode identAfterCode) := rfl

def identEnv (start limit cursor : Nat) : Env :=
  [("start@811",u64 start),("limit@824",u64 limit),("i@857",u64 cursor)]

noncomputable def identAtom (a : EntryInput) (m : Mem) :=
  atReadAtom LaserFragment.fn_945.locals ["start@811","limit@824"] a m
    "$callArgument46" "$callResult47" ⟨"scan.lsr",41,58,[]⟩

noncomputable def identExec (a : EntryInput) (m : Mem) (env : Env) (stmt : Stmt) :=
  execControl (identAtom a m) LaserFragment.fn_945.locals ["start@811","limit@824"] (sourceLengths a) env stmt

end Validator.Showcase.FragmentV1.Lexer.Scanners
