import Validator.Showcase.LexerLeaf.Scanners.NumberPaddingCertificates
import Validator.Showcase.LexerLeaf.Scanners.NumberSequence

/-!
[observed] Exact frozen phase subterms; their original sequence association is retained.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — numeric phase composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384

def numberPhase0 : Stmt := (.seq (.seq (.assign "$initializer0" (.lit (.bits .w64 0)))
 (.seq (.assign "integer_digits@4947" (.local "$initializer0"))
 (.assign "$initializer1" (.lit (.bits .w64 0)))))
 (.seq (.seq (.assign "zeros@4981" (.local "$initializer1"))
 (.assign "$initializer2" (.lit (.bits .w64 0))))
 (.seq (.assign "significant@5006" (.local "$initializer2"))
 (.assign "$initializer3" (.lit (.bool false))))))

def numberPhase1 : Stmt := (.seq (.seq (.assign "fraction@5038" (.local "$initializer3"))
 (.assign "$initializer4" (.lit (.bits .w64 0))))
 (.seq (.assign "comparison@5065" (.local "$initializer4"))
 (.assign "$initializer5" (.local "begin@4894"))))

def numberPhase2 : Stmt := (.assign "pos@5095" (.local "$initializer5"))

def numberPhase3 : Stmt := (.while (.seq (.seq (.seq (.assign "$lhs6" (.local "pos@5095"))
 (.assign "$rhs7" (.local "end@4907")))
 (.seq (.assign "$shortCircuitLeft8" (.binary .lt .unsigned (.local "$lhs6") (.local "$rhs7")))
 (.assign "$shortCircuitResult9" (.local "$shortCircuitLeft8"))))
 (.seq (.seq (.ite .skip (.local "$shortCircuitLeft8") (.seq (.seq (.assign "$index10" (.local "pos@5095"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index10") (.len "b")) ⟨"number.lsr", 327, 22, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField11" "b" (.local "$index10") "value" (.guard ⟨"number.lsr", 327, 22, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$equalityLeft12" (.local "$loadField11"))
 (.seq (.assign "$equalityRight13" (.lit (.bits .w8 101)))
 (.assign "$shortCircuitResult9" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft12") (.local "$equalityRight13")))))))) .skip)
 (.assign "$shortCircuitLeft14" (.local "$shortCircuitResult9")))
 (.seq (.assign "$shortCircuitResult15" (.local "$shortCircuitLeft14"))
 (.ite .skip (.local "$shortCircuitLeft14") (.seq (.seq (.assign "$index16" (.local "pos@5095"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index16") (.len "b")) ⟨"number.lsr", 327, 39, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField17" "b" (.local "$index16") "value" (.guard ⟨"number.lsr", 327, 39, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$equalityLeft18" (.local "$loadField17"))
 (.seq (.assign "$equalityRight19" (.lit (.bits .w8 69)))
 (.assign "$shortCircuitResult15" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft18") (.local "$equalityRight19")))))))) .skip)))) (.local "$shortCircuitResult15") ⟨"while@5109", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "pos@5095") (.local "end@4907"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"number.lsr", 327, 52, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "pos@5095") (.local "end@4907")) (.binary .le .unsigned (.local "end@4907") (.len "b"))), ⟨"number.lsr", 327, 52, []⟩⟩], (.binary .sub .unsigned (.local "end@4907") (.local "pos@5095")), ⟨"number.lsr", 327, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@4907") (.local "pos@5095") (0) (9007199254740991))), ⟨"number.lsr", 327, 91, []⟩⟩], [], []⟩ (.seq (.seq (.seq (.seq (.assign "$index20" (.local "pos@5095"))
 (.guard (.binary .lt .unsigned (.local "$index20") (.len "b")) ⟨"number.lsr", 328, 13, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.load "$loadField21" "b" (.local "$index20") "value" (.guard ⟨"number.lsr", 328, 13, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$initializer22" (.local "$loadField21"))))
 (.seq (.seq (.assign "d@5227" (.local "$initializer22"))
 (.assign "$compoundPlace23" (.local "pos@5095")))
 (.seq (.assign "$assignmentRhs24" (.lit (.bits .w64 1)))
 (.guard (.safe .add .unsigned (.local "$compoundPlace23") (.local "$assignmentRhs24") (0) (9007199254740991)) ⟨"number.lsr", 329, 5, []⟩ "E_OVERFLOW"))))
 (.seq (.seq (.seq (.assign "pos@5095" (.binary .add .unsigned (.local "$compoundPlace23") (.local "$assignmentRhs24")))
 (.ite (.seq (.assign "$equalityLeft25" (.local "d@5227"))
 (.assign "$equalityRight26" (.lit (.bits .w8 46)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft25") (.local "$equalityRight26"))) (.seq (.assign "$assignmentRhs27" (.lit (.bool true)))
 (.seq (.assign "fraction@5038" (.local "$assignmentRhs27"))
 .continueLoop)) .skip))
 (.seq (.ite .skip (.boolNot (.local "fraction@5038")) (.seq (.seq (.assign "$compoundPlace28" (.local "integer_digits@4947"))
 (.assign "$assignmentRhs29" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .signed (.local "$compoundPlace28") (.local "$assignmentRhs29") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 335, 7, []⟩ "E_OVERFLOW")
 (.assign "integer_digits@4947" (.binary .add .signed (.local "$compoundPlace28") (.local "$assignmentRhs29"))))) .skip)
 (.ite (.seq (.seq (.assign "$equalityLeft30" (.local "significant@5006"))
 (.assign "$equalityRight31" (.lit (.bits .w64 0))))
 (.seq (.assign "$shortCircuitLeft32" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft30") (.local "$equalityRight31"))))
 (.seq (.assign "$shortCircuitResult33" (.local "$shortCircuitLeft32"))
 (.ite .skip (.local "$shortCircuitLeft32") (.seq (.assign "$equalityLeft34" (.local "d@5227"))
 (.seq (.assign "$equalityRight35" (.lit (.bits .w8 48)))
 (.assign "$shortCircuitResult33" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft34") (.local "$equalityRight35")))))) .skip)))) (.local "$shortCircuitResult33") (.seq (.seq (.assign "$compoundPlace36" (.local "zeros@4981"))
 (.assign "$assignmentRhs37" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .signed (.local "$compoundPlace36") (.local "$assignmentRhs37") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 338, 7, []⟩ "E_OVERFLOW")
 (.seq (.assign "zeros@4981" (.binary .add .signed (.local "$compoundPlace36") (.local "$assignmentRhs37")))
 .continueLoop))) .skip)))
 (.seq (.seq (.ite (.seq (.assign "$equalityLeft38" (.local "comparison@5065"))
 (.assign "$equalityRight39" (.lit (.bits .w64 0)))) (.andThen (.lit (.bool true)) (.binary .eq .signed (.local "$equalityLeft38") (.local "$equalityRight39"))) (.seq (.seq (.assign "$callArgument40" (.local "significant@5006"))
 (.call ["$callResult41"] "threshold_digit" [(.value (.local "$callArgument40"))] ⟨"number.lsr", 342, 15, []⟩))
 (.seq (.assign "$initializer42" (.local "$callResult41"))
 (.seq (.assign "t@5472" (.local "$initializer42"))
 (.ite (.seq (.assign "$lhs43" (.local "d@5227"))
 (.assign "$rhs44" (.local "t@5472"))) (.binary .lt .unsigned (.local "$lhs43") (.local "$rhs44")) (.seq (.assign "$assignmentRhs45" (.lit (.bits .w64 18446744073709551615)))
 (.assign "comparison@5065" (.local "$assignmentRhs45"))) (.ite (.seq (.assign "$lhs46" (.local "d@5227"))
 (.assign "$rhs47" (.local "t@5472"))) (.binary .gt .unsigned (.local "$lhs46") (.local "$rhs47")) (.seq (.assign "$assignmentRhs48" (.lit (.bits .w64 1)))
 (.assign "comparison@5065" (.local "$assignmentRhs48"))) .skip))))) .skip)
 (.assign "$compoundPlace49" (.local "significant@5006")))
 (.seq (.assign "$assignmentRhs50" (.lit (.bits .w64 1)))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace49") (.local "$assignmentRhs50") (0) (9007199254740991)) ⟨"number.lsr", 349, 5, []⟩ "E_OVERFLOW")
 (.assign "significant@5006" (.binary .add .unsigned (.local "$compoundPlace49") (.local "$assignmentRhs50")))))))))

def numberPhase4 : Stmt := (.seq (.ite (.seq (.assign "$equalityLeft51" (.local "significant@5006"))
 (.assign "$equalityRight52" (.lit (.bits .w64 0)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft51") (.local "$equalityRight52"))) (.ret [(.lit (.bool false))]) .skip)
 (.assign "$initializer53" (.lit (.bits .w64 0))))

def numberPhase5 : Stmt := (.assign "exponent@5850" (.local "$initializer53"))

def numberPhase6 : Stmt := (.ite (.seq (.assign "$lhs54" (.local "pos@5095"))
 (.assign "$rhs55" (.local "end@4907"))) (.binary .lt .unsigned (.local "$lhs54") (.local "$rhs55")) (.seq (.seq (.seq (.assign "$compoundPlace56" (.local "pos@5095"))
 (.seq (.assign "$assignmentRhs57" (.lit (.bits .w64 1)))
 (.guard (.safe .add .unsigned (.local "$compoundPlace56") (.local "$assignmentRhs57") (0) (9007199254740991)) ⟨"number.lsr", 358, 5, []⟩ "E_OVERFLOW")))
 (.seq (.seq (.assign "pos@5095" (.binary .add .unsigned (.local "$compoundPlace56") (.local "$assignmentRhs57")))
 (.assign "$index58" (.local "pos@5095")))
 (.seq (.guard (.binary .lt .unsigned (.local "$index58") (.len "b")) ⟨"number.lsr", 359, 20, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField59" "b" (.local "$index58") "value" (.guard ⟨"number.lsr", 359, 20, []⟩ "E_INDEX_OUT_OF_RANGE")))))
 (.seq (.seq (.assign "$equalityLeft60" (.local "$loadField59"))
 (.seq (.assign "$equalityRight61" (.lit (.bits .w8 45)))
 (.assign "$initializer62" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft60") (.local "$equalityRight61"))))))
 (.seq (.seq (.assign "negative@5906" (.local "$initializer62"))
 (.ite (.seq (.seq (.seq (.assign "$index63" (.local "pos@5095"))
 (.guard (.binary .lt .unsigned (.local "$index63") (.len "b")) ⟨"number.lsr", 360, 8, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.load "$loadField64" "b" (.local "$index63") "value" (.guard ⟨"number.lsr", 360, 8, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$equalityLeft65" (.local "$loadField64"))))
 (.seq (.seq (.assign "$equalityRight66" (.lit (.bits .w8 43)))
 (.assign "$shortCircuitLeft67" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft65") (.local "$equalityRight66")))))
 (.seq (.assign "$shortCircuitResult68" (.local "$shortCircuitLeft67"))
 (.ite .skip (.local "$shortCircuitLeft67") .skip (.seq (.seq (.assign "$index69" (.local "pos@5095"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index69") (.len "b")) ⟨"number.lsr", 360, 24, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField70" "b" (.local "$index69") "value" (.guard ⟨"number.lsr", 360, 24, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$equalityLeft71" (.local "$loadField70"))
 (.seq (.assign "$equalityRight72" (.lit (.bits .w8 45)))
 (.assign "$shortCircuitResult68" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft71") (.local "$equalityRight72"))))))))))) (.local "$shortCircuitResult68") (.seq (.seq (.assign "$compoundPlace73" (.local "pos@5095"))
 (.assign "$assignmentRhs74" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace73") (.local "$assignmentRhs74") (0) (9007199254740991)) ⟨"number.lsr", 361, 7, []⟩ "E_OVERFLOW")
 (.assign "pos@5095" (.binary .add .unsigned (.local "$compoundPlace73") (.local "$assignmentRhs74"))))) .skip))
 (.seq (.while (.seq (.assign "$lhs75" (.local "pos@5095"))
 (.assign "$rhs76" (.local "end@4907"))) (.binary .lt .unsigned (.local "$lhs75") (.local "$rhs76")) ⟨"while@5993", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "pos@5095") (.local "end@4907"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"number.lsr", 363, 21, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "pos@5095") (.local "end@4907")) (.binary .le .unsigned (.local "end@4907") (.len "b"))), ⟨"number.lsr", 363, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@4907") (.local "pos@5095")), ⟨"number.lsr", 363, 5, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@4907") (.local "pos@5095") (0) (9007199254740991))), ⟨"number.lsr", 363, 60, []⟩⟩], [], []⟩ (.seq (.seq (.ite (.seq (.assign "$lhs77" (.local "exponent@5850"))
 (.assign "$rhs78" (.lit (.bits .w64 65536)))) (.binary .lt .signed (.local "$lhs77") (.local "$rhs78")) (.seq (.seq (.seq (.seq (.assign "$lhs79" (.local "exponent@5850"))
 (.assign "$rhs80" (.lit (.bits .w64 10))))
 (.seq (.guard (.safe .mul .signed (.local "$lhs79") (.local "$rhs80") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 365, 20, []⟩ "E_OVERFLOW")
 (.assign "$lhs81" (.binary .mul .signed (.local "$lhs79") (.local "$rhs80")))))
 (.seq (.seq (.assign "$index82" (.local "pos@5095"))
 (.guard (.binary .lt .unsigned (.local "$index82") (.len "b")) ⟨"number.lsr", 365, 37, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.load "$loadField83" "b" (.local "$index82") "value" (.guard ⟨"number.lsr", 365, 37, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$lhs84" (.local "$loadField83")))))
 (.seq (.seq (.seq (.assign "$rhs85" (.lit (.bits .w8 48)))
 (.guard (.safe .sub .unsigned (.local "$lhs84") (.local "$rhs85") (0) (255)) ⟨"number.lsr", 365, 36, []⟩ "E_OVERFLOW"))
 (.seq (.assign "$castArg86" (.binary .sub .unsigned (.local "$lhs84") (.local "$rhs85")))
 (.guard (.inRange .unsigned (.local "$castArg86") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 365, 36, []⟩ "E_OVERFLOW")))
 (.seq (.seq (.assign "$rhs87" (.cast .w64 .unsigned (.local "$castArg86")))
 (.guard (.safe .add .signed (.local "$lhs81") (.local "$rhs87") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 365, 20, []⟩ "E_OVERFLOW"))
 (.seq (.assign "$assignmentRhs88" (.binary .add .signed (.local "$lhs81") (.local "$rhs87")))
 (.assign "exponent@5850" (.local "$assignmentRhs88")))))) .skip)
 (.assign "$compoundPlace89" (.local "pos@5095")))
 (.seq (.assign "$assignmentRhs90" (.lit (.bits .w64 1)))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace89") (.local "$assignmentRhs90") (0) (9007199254740991)) ⟨"number.lsr", 367, 7, []⟩ "E_OVERFLOW")
 (.assign "pos@5095" (.binary .add .unsigned (.local "$compoundPlace89") (.local "$assignmentRhs90")))))))
 (.ite .skip (.local "negative@5906") (.seq (.seq (.assign "$negArg91" (.local "exponent@5850"))
 (.guard (.safe .sub .signed (.lit (.bits .w64 0)) (.local "$negArg91") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 370, 18, []⟩ "E_OVERFLOW"))
 (.seq (.assign "$assignmentRhs92" (.binary .sub .signed (.lit (.bits .w64 0)) (.local "$negArg91")))
 (.assign "exponent@5850" (.local "$assignmentRhs92")))) .skip))))) .skip)

def numberPhase7 : Stmt := (.assign "$lhs93" (.local "integer_digits@4947"))

def numberPhase8 : Stmt := (.seq (.seq (.assign "$rhs94" (.local "zeros@4981"))
 (.guard (.safe .sub .signed (.local "$lhs93") (.local "$rhs94") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 373, 15, []⟩ "E_OVERFLOW"))
 (.seq (.assign "$lhs95" (.binary .sub .signed (.local "$lhs93") (.local "$rhs94")))
 (.assign "$rhs96" (.local "exponent@5850"))))

def numberPhase9 : Stmt := (.seq (.seq (.guard (.safe .add .signed (.local "$lhs95") (.local "$rhs96") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 373, 15, []⟩ "E_OVERFLOW")
 (.assign "$initializer97" (.binary .add .signed (.local "$lhs95") (.local "$rhs96"))))
 (.seq (.assign "order@6244" (.local "$initializer97"))
 (.ite (.seq (.assign "$equalityLeft98" (.local "order@6244"))
 (.assign "$equalityRight99" (.lit (.bits .w64 309)))) (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .signed (.local "$equalityLeft98") (.local "$equalityRight99")))) (.seq (.assign "$lhs100" (.local "order@6244"))
 (.seq (.assign "$rhs101" (.lit (.bits .w64 309)))
 (.ret [(.binary .gt .signed (.local "$lhs100") (.local "$rhs101"))]))) .skip)))

def numberPhase10 : Stmt := (.ite (.seq (.seq (.assign "$equalityLeft102" (.local "comparison@5065"))
 (.assign "$equalityRight103" (.lit (.bits .w64 0))))
 (.seq (.assign "$shortCircuitLeft104" (.andThen (.lit (.bool true)) (.binary .eq .signed (.local "$equalityLeft102") (.local "$equalityRight103"))))
 (.seq (.assign "$shortCircuitResult105" (.local "$shortCircuitLeft104"))
 (.ite .skip (.local "$shortCircuitLeft104") (.seq (.assign "$lhs106" (.local "significant@5006"))
 (.seq (.assign "$rhs107" (.lit (.bits .w64 309)))
 (.assign "$shortCircuitResult105" (.binary .lt .unsigned (.local "$lhs106") (.local "$rhs107"))))) .skip)))) (.local "$shortCircuitResult105") (.while (.seq (.assign "$lhs108" (.local "significant@5006"))
 (.assign "$rhs109" (.lit (.bits .w64 309)))) (.binary .lt .unsigned (.local "$lhs108") (.local "$rhs109")) ⟨"while@6381", [⟨(.andThen (.lit (.bool true)) (.lit (.bool true))), ⟨"number.lsr", 378, 29, []⟩⟩, ⟨(.binary .le .unsigned (.local "significant@5006") (.lit (.bits .w64 309))), ⟨"number.lsr", 378, 29, []⟩⟩], (.binary .sub .unsigned (.lit (.bits .w64 309)) (.local "significant@5006")), ⟨"number.lsr", 378, 5, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.lit (.bits .w64 309)) (.local "significant@5006") (0) (9007199254740991))), ⟨"number.lsr", 378, 58, []⟩⟩], [], []⟩ (.seq (.seq (.ite (.seq (.seq (.assign "$callArgument110" (.local "significant@5006"))
 (.call ["$callResult111"] "threshold_digit" [(.value (.local "$callArgument110"))] ⟨"number.lsr", 379, 10, []⟩))
 (.seq (.assign "$equalityLeft112" (.local "$callResult111"))
 (.assign "$equalityRight113" (.lit (.bits .w8 48))))) (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft112") (.local "$equalityRight113")))) (.ret [(.lit (.bool false))]) .skip)
 (.assign "$compoundPlace114" (.local "significant@5006")))
 (.seq (.assign "$assignmentRhs115" (.lit (.bits .w64 1)))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace114") (.local "$assignmentRhs115") (0) (9007199254740991)) ⟨"number.lsr", 382, 7, []⟩ "E_OVERFLOW")
 (.assign "significant@5006" (.binary .add .unsigned (.local "$compoundPlace114") (.local "$assignmentRhs115"))))))) .skip)

def numberPhase11 : Stmt := (.assign "$lhs116" (.local "comparison@5065"))

def numberPhase12 : Stmt := (.seq (.assign "$rhs117" (.lit (.bits .w64 0)))
 (.ret [(.binary .ge .signed (.local "$lhs116") (.local "$rhs117"))]))

theorem number_body_phases : LaserFragment.fn_938.body = (.seq (.seq numberPhase0 (.seq numberPhase1 (.seq (.seq numberPhase2 numberPhase3) numberPhase4))) (.seq (.seq (.seq numberPhase5 (.seq numberPhase6 numberPhase7)) numberPhase8) (.seq numberPhase9 (.seq (.seq numberPhase10 numberPhase11) numberPhase12)))) := rfl

def numberExpPhasePrep : Stmt := (.seq (.assign "$lhs54" (.local "pos@5095"))
 (.assign "$rhs55" (.local "end@4907")))

def numberExpPhaseCond : Expr := (.binary .lt .unsigned (.local "$lhs54") (.local "$rhs55"))

def numberExpPhase0 : Stmt := (.seq (.seq (.assign "$compoundPlace56" (.local "pos@5095"))
 (.seq (.assign "$assignmentRhs57" (.lit (.bits .w64 1)))
 (.guard (.safe .add .unsigned (.local "$compoundPlace56") (.local "$assignmentRhs57") (0) (9007199254740991)) ⟨"number.lsr", 358, 5, []⟩ "E_OVERFLOW")))
 (.seq (.seq (.assign "pos@5095" (.binary .add .unsigned (.local "$compoundPlace56") (.local "$assignmentRhs57")))
 (.assign "$index58" (.local "pos@5095")))
 (.seq (.guard (.binary .lt .unsigned (.local "$index58") (.len "b")) ⟨"number.lsr", 359, 20, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField59" "b" (.local "$index58") "value" (.guard ⟨"number.lsr", 359, 20, []⟩ "E_INDEX_OUT_OF_RANGE")))))

def numberExpPhase1 : Stmt := (.seq (.assign "$equalityLeft60" (.local "$loadField59"))
 (.seq (.assign "$equalityRight61" (.lit (.bits .w8 45)))
 (.assign "$initializer62" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft60") (.local "$equalityRight61"))))))

def numberExpPhase2 : Stmt := (.seq (.assign "negative@5906" (.local "$initializer62"))
 (.ite (.seq (.seq (.seq (.assign "$index63" (.local "pos@5095"))
 (.guard (.binary .lt .unsigned (.local "$index63") (.len "b")) ⟨"number.lsr", 360, 8, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.load "$loadField64" "b" (.local "$index63") "value" (.guard ⟨"number.lsr", 360, 8, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$equalityLeft65" (.local "$loadField64"))))
 (.seq (.seq (.assign "$equalityRight66" (.lit (.bits .w8 43)))
 (.assign "$shortCircuitLeft67" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft65") (.local "$equalityRight66")))))
 (.seq (.assign "$shortCircuitResult68" (.local "$shortCircuitLeft67"))
 (.ite .skip (.local "$shortCircuitLeft67") .skip (.seq (.seq (.assign "$index69" (.local "pos@5095"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index69") (.len "b")) ⟨"number.lsr", 360, 24, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField70" "b" (.local "$index69") "value" (.guard ⟨"number.lsr", 360, 24, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$equalityLeft71" (.local "$loadField70"))
 (.seq (.assign "$equalityRight72" (.lit (.bits .w8 45)))
 (.assign "$shortCircuitResult68" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft71") (.local "$equalityRight72"))))))))))) (.local "$shortCircuitResult68") (.seq (.seq (.assign "$compoundPlace73" (.local "pos@5095"))
 (.assign "$assignmentRhs74" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace73") (.local "$assignmentRhs74") (0) (9007199254740991)) ⟨"number.lsr", 361, 7, []⟩ "E_OVERFLOW")
 (.assign "pos@5095" (.binary .add .unsigned (.local "$compoundPlace73") (.local "$assignmentRhs74"))))) .skip))

def numberExpPhase3 : Stmt := (.while (.seq (.assign "$lhs75" (.local "pos@5095"))
 (.assign "$rhs76" (.local "end@4907"))) (.binary .lt .unsigned (.local "$lhs75") (.local "$rhs76")) ⟨"while@5993", [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "pos@5095") (.local "end@4907"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"number.lsr", 363, 21, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "pos@5095") (.local "end@4907")) (.binary .le .unsigned (.local "end@4907") (.len "b"))), ⟨"number.lsr", 363, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@4907") (.local "pos@5095")), ⟨"number.lsr", 363, 5, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@4907") (.local "pos@5095") (0) (9007199254740991))), ⟨"number.lsr", 363, 60, []⟩⟩], [], []⟩ (.seq (.seq (.ite (.seq (.assign "$lhs77" (.local "exponent@5850"))
 (.assign "$rhs78" (.lit (.bits .w64 65536)))) (.binary .lt .signed (.local "$lhs77") (.local "$rhs78")) (.seq (.seq (.seq (.seq (.assign "$lhs79" (.local "exponent@5850"))
 (.assign "$rhs80" (.lit (.bits .w64 10))))
 (.seq (.guard (.safe .mul .signed (.local "$lhs79") (.local "$rhs80") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 365, 20, []⟩ "E_OVERFLOW")
 (.assign "$lhs81" (.binary .mul .signed (.local "$lhs79") (.local "$rhs80")))))
 (.seq (.seq (.assign "$index82" (.local "pos@5095"))
 (.guard (.binary .lt .unsigned (.local "$index82") (.len "b")) ⟨"number.lsr", 365, 37, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.load "$loadField83" "b" (.local "$index82") "value" (.guard ⟨"number.lsr", 365, 37, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.assign "$lhs84" (.local "$loadField83")))))
 (.seq (.seq (.seq (.assign "$rhs85" (.lit (.bits .w8 48)))
 (.guard (.safe .sub .unsigned (.local "$lhs84") (.local "$rhs85") (0) (255)) ⟨"number.lsr", 365, 36, []⟩ "E_OVERFLOW"))
 (.seq (.assign "$castArg86" (.binary .sub .unsigned (.local "$lhs84") (.local "$rhs85")))
 (.guard (.inRange .unsigned (.local "$castArg86") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 365, 36, []⟩ "E_OVERFLOW")))
 (.seq (.seq (.assign "$rhs87" (.cast .w64 .unsigned (.local "$castArg86")))
 (.guard (.safe .add .signed (.local "$lhs81") (.local "$rhs87") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 365, 20, []⟩ "E_OVERFLOW"))
 (.seq (.assign "$assignmentRhs88" (.binary .add .signed (.local "$lhs81") (.local "$rhs87")))
 (.assign "exponent@5850" (.local "$assignmentRhs88")))))) .skip)
 (.assign "$compoundPlace89" (.local "pos@5095")))
 (.seq (.assign "$assignmentRhs90" (.lit (.bits .w64 1)))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace89") (.local "$assignmentRhs90") (0) (9007199254740991)) ⟨"number.lsr", 367, 7, []⟩ "E_OVERFLOW")
 (.assign "pos@5095" (.binary .add .unsigned (.local "$compoundPlace89") (.local "$assignmentRhs90")))))))

def numberExpPhase4 : Stmt := (.ite .skip (.local "negative@5906") (.seq (.seq (.assign "$negArg91" (.local "exponent@5850"))
 (.guard (.safe .sub .signed (.lit (.bits .w64 0)) (.local "$negArg91") (-9223372036854775808) (9223372036854775807)) ⟨"number.lsr", 370, 18, []⟩ "E_OVERFLOW"))
 (.seq (.assign "$assignmentRhs92" (.binary .sub .signed (.lit (.bits .w64 0)) (.local "$negArg91")))
 (.assign "exponent@5850" (.local "$assignmentRhs92")))) .skip)

theorem number_exponent_phase : numberPhase6 = .ite numberExpPhasePrep numberExpPhaseCond (.seq numberExpPhase0 (.seq numberExpPhase1 (.seq numberExpPhase2 (.seq numberExpPhase3 numberExpPhase4)))) .skip := rfl

def numberPaddingPhasePrep : Stmt := (.seq (.seq (.assign "$equalityLeft102" (.local "comparison@5065"))
 (.assign "$equalityRight103" (.lit (.bits .w64 0))))
 (.seq (.assign "$shortCircuitLeft104" (.andThen (.lit (.bool true)) (.binary .eq .signed (.local "$equalityLeft102") (.local "$equalityRight103"))))
 (.seq (.assign "$shortCircuitResult105" (.local "$shortCircuitLeft104"))
 (.ite .skip (.local "$shortCircuitLeft104") (.seq (.assign "$lhs106" (.local "significant@5006"))
 (.seq (.assign "$rhs107" (.lit (.bits .w64 309)))
 (.assign "$shortCircuitResult105" (.binary .lt .unsigned (.local "$lhs106") (.local "$rhs107"))))) .skip))))

def numberPaddingPhaseCond : Expr := (.local "$shortCircuitResult105")

theorem number_padding_phase : numberPhase10 = .ite numberPaddingPhasePrep numberPaddingPhaseCond numberPaddingLoop .skip := rfl

@[simp] theorem number_phase_0_loop : numberHasLoop numberPhase0 = false := rfl

@[simp] theorem number_phase_1_loop : numberHasLoop numberPhase1 = false := rfl

@[simp] theorem number_phase_2_loop : numberHasLoop numberPhase2 = false := rfl

@[simp] theorem number_phase_3_loop : numberHasLoop numberPhase3 = true := rfl

@[simp] theorem number_phase_4_loop : numberHasLoop numberPhase4 = false := rfl

@[simp] theorem number_phase_5_loop : numberHasLoop numberPhase5 = false := rfl

@[simp] theorem number_phase_6_loop : numberHasLoop numberPhase6 = true := rfl

@[simp] theorem number_phase_7_loop : numberHasLoop numberPhase7 = false := rfl

@[simp] theorem number_phase_8_loop : numberHasLoop numberPhase8 = false := rfl

@[simp] theorem number_phase_9_loop : numberHasLoop numberPhase9 = false := rfl

@[simp] theorem number_phase_10_loop : numberHasLoop numberPhase10 = true := rfl

@[simp] theorem number_phase_11_loop : numberHasLoop numberPhase11 = false := rfl

@[simp] theorem number_phase_12_loop : numberHasLoop numberPhase12 = false := rfl

end Validator.Showcase.FragmentV1.Lexer.Scanners
