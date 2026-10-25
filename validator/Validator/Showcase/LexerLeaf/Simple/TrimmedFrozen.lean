import Validator.Showcase.LexerLeaf.Simple.At

/-!
[observed] Constructor subterms and local declarations of frozen F0000.lean.
[inferred] These named reduction certificates share kernel work across cases;
`TrimmedParts` proves every subterm projection equal to its code below.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked frozen-body decomposition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def trimmedInitCode : Stmt := (.seq (.assign "$initializer0" (.local "finish@4980"))
 (.assign "end@5014" (.local "$initializer0")))

def trimmedPrepCode : Stmt := (.seq (.assign "$lhs1" (.local "end@5014"))
 (.assign "$rhs2" (.local "begin@4967")))

def trimmedCondCode : Expr := (.binary .gt .unsigned (.local "$lhs1") (.local "$rhs2"))

def trimmedAnnCode : LoopAnn := ⟨"while@5029", [⟨(.andThen (.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "begin@4967") (.local "end@5014"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))) (.orElse (.boolNot (.andThen (.binary .le .unsigned (.local "begin@4967") (.local "end@5014")) (.binary .le .unsigned (.local "end@5014") (.local "finish@4980")))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"scan.lsr", 156, 21, []⟩⟩, ⟨(.andThen (.andThen (.binary .le .unsigned (.local "begin@4967") (.local "end@5014")) (.binary .le .unsigned (.local "end@5014") (.local "finish@4980"))) (.binary .le .unsigned (.local "finish@4980") (.len "b"))), ⟨"scan.lsr", 156, 21, []⟩⟩], (.binary .sub .unsigned (.local "end@5014") (.local "begin@4967")), ⟨"scan.lsr", 156, 3, []⟩, [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .sub .unsigned (.local "end@5014") (.local "begin@4967") (0) (9007199254740991))), ⟨"scan.lsr", 156, 82, []⟩⟩], [], []⟩

def trimmedLoadCode : Stmt := (.seq (.seq (.assign "$lhs3" (.local "end@5014"))
 (.seq (.assign "$rhs4" (.lit (.bits .w64 1)))
 (.guard (.safe .sub .unsigned (.local "$lhs3") (.local "$rhs4") (0) (9007199254740991)) ⟨"scan.lsr", 157, 15, []⟩ "E_OVERFLOW")))
 (.seq (.assign "$index5" (.binary .sub .unsigned (.local "$lhs3") (.local "$rhs4")))
 (.seq (.guard (.binary .lt .unsigned (.local "$index5") (.len "b")) ⟨"scan.lsr", 157, 13, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField6" "b" (.local "$index5") "value" (.guard ⟨"scan.lsr", 157, 13, []⟩ "E_INDEX_OUT_OF_RANGE")))))

def trimmedAsciiCode : Stmt := (.seq (.assign "$initializer7" (.local "$loadField6"))
 (.seq (.assign "c@5140" (.local "$initializer7"))
 (.ite (.seq (.seq (.assign "$equalityLeft8" (.local "c@5140"))
 (.assign "$equalityRight9" (.lit (.bits .w8 32))))
 (.seq (.assign "$shortCircuitLeft10" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft8") (.local "$equalityRight9"))))
 (.seq (.assign "$shortCircuitResult11" (.local "$shortCircuitLeft10"))
 (.ite .skip (.local "$shortCircuitLeft10") .skip (.seq (.seq (.assign "$lhs12" (.local "c@5140"))
 (.seq (.assign "$rhs13" (.lit (.bits .w8 9)))
 (.assign "$shortCircuitLeft14" (.binary .ge .unsigned (.local "$lhs12") (.local "$rhs13")))))
 (.seq (.assign "$shortCircuitResult15" (.local "$shortCircuitLeft14"))
 (.seq (.ite .skip (.local "$shortCircuitLeft14") (.seq (.assign "$lhs16" (.local "c@5140"))
 (.seq (.assign "$rhs17" (.lit (.bits .w8 13)))
 (.assign "$shortCircuitResult15" (.binary .le .unsigned (.local "$lhs16") (.local "$rhs17"))))) .skip)
 (.assign "$shortCircuitResult11" (.local "$shortCircuitResult15"))))))))) (.local "$shortCircuitResult11") (.seq (.seq (.assign "$compoundPlace18" (.local "end@5014"))
 (.assign "$assignmentRhs19" (.lit (.bits .w64 1))))
 (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace18") (.local "$assignmentRhs19") (0) (9007199254740991)) ⟨"scan.lsr", 159, 7, []⟩ "E_OVERFLOW")
 (.seq (.assign "end@5014" (.binary .sub .unsigned (.local "$compoundPlace18") (.local "$assignmentRhs19")))
 .continueLoop))) .skip)))

def trimmedTwoCode : Stmt := (.ite (.seq (.seq (.seq (.assign "$lhs20" (.local "end@5014"))
 (.assign "$lhs21" (.local "begin@4967")))
 (.seq (.assign "$rhs22" (.lit (.bits .w64 2)))
 (.seq (.guard (.safe .add .unsigned (.local "$lhs21") (.local "$rhs22") (0) (9007199254740991)) ⟨"scan.lsr", 162, 15, []⟩ "E_OVERFLOW")
 (.assign "$rhs23" (.binary .add .unsigned (.local "$lhs21") (.local "$rhs22"))))))
 (.seq (.seq (.assign "$shortCircuitLeft24" (.binary .ge .unsigned (.local "$lhs20") (.local "$rhs23")))
 (.seq (.assign "$shortCircuitResult25" (.local "$shortCircuitLeft24"))
 (.ite .skip (.local "$shortCircuitLeft24") (.seq (.seq (.seq (.assign "$lhs26" (.local "end@5014"))
 (.assign "$rhs27" (.lit (.bits .w64 2))))
 (.seq (.guard (.safe .sub .unsigned (.local "$lhs26") (.local "$rhs27") (0) (9007199254740991)) ⟨"scan.lsr", 162, 30, []⟩ "E_OVERFLOW")
 (.assign "$index28" (.binary .sub .unsigned (.local "$lhs26") (.local "$rhs27")))))
 (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index28") (.len "b")) ⟨"scan.lsr", 162, 28, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField29" "b" (.local "$index28") "value" (.guard ⟨"scan.lsr", 162, 28, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq (.assign "$equalityLeft30" (.local "$loadField29"))
 (.seq (.assign "$equalityRight31" (.lit (.bits .w8 194)))
 (.assign "$shortCircuitResult25" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft30") (.local "$equalityRight31")))))))) .skip)))
 (.seq (.assign "$shortCircuitLeft32" (.local "$shortCircuitResult25"))
 (.seq (.assign "$shortCircuitResult33" (.local "$shortCircuitLeft32"))
 (.ite .skip (.local "$shortCircuitLeft32") (.seq (.seq (.assign "$equalityLeft34" (.local "c@5140"))
 (.seq (.assign "$equalityRight35" (.lit (.bits .w8 133)))
 (.assign "$shortCircuitLeft36" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft34") (.local "$equalityRight35"))))))
 (.seq (.assign "$shortCircuitResult37" (.local "$shortCircuitLeft36"))
 (.seq (.ite .skip (.local "$shortCircuitLeft36") .skip (.seq (.assign "$equalityLeft38" (.local "c@5140"))
 (.seq (.assign "$equalityRight39" (.lit (.bits .w8 160)))
 (.assign "$shortCircuitResult37" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft38") (.local "$equalityRight39")))))))
 (.assign "$shortCircuitResult33" (.local "$shortCircuitResult37"))))) .skip))))) (.local "$shortCircuitResult33") (.seq (.seq (.assign "$compoundPlace40" (.local "end@5014"))
 (.assign "$assignmentRhs41" (.lit (.bits .w64 2))))
 (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace40") (.local "$assignmentRhs41") (0) (9007199254740991)) ⟨"scan.lsr", 163, 7, []⟩ "E_OVERFLOW")
 (.seq (.assign "end@5014" (.binary .sub .unsigned (.local "$compoundPlace40") (.local "$assignmentRhs41")))
 .continueLoop))) .skip)

def trimmedThreeCode : Stmt := (.ite (.seq (.seq (.assign "$lhs42" (.local "end@5014"))
 (.assign "$lhs43" (.local "begin@4967")))
 (.seq (.assign "$rhs44" (.lit (.bits .w64 3)))
 (.seq (.guard (.safe .add .unsigned (.local "$lhs43") (.local "$rhs44") (0) (9007199254740991)) ⟨"scan.lsr", 166, 15, []⟩ "E_OVERFLOW")
 (.assign "$rhs45" (.binary .add .unsigned (.local "$lhs43") (.local "$rhs44")))))) (.binary .ge .unsigned (.local "$lhs42") (.local "$rhs45")) (.seq (.seq (.seq (.seq (.assign "$lhs46" (.local "end@5014"))
 (.assign "$rhs47" (.lit (.bits .w64 3))))
 (.seq (.guard (.safe .sub .unsigned (.local "$lhs46") (.local "$rhs47") (0) (9007199254740991)) ⟨"scan.lsr", 167, 17, []⟩ "E_OVERFLOW")
 (.assign "$index48" (.binary .sub .unsigned (.local "$lhs46") (.local "$rhs47")))))
 (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index48") (.len "b")) ⟨"scan.lsr", 167, 15, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField49" "b" (.local "$index48") "value" (.guard ⟨"scan.lsr", 167, 15, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq (.assign "$initializer50" (.local "$loadField49"))
 (.assign "a@5374" (.local "$initializer50")))))
 (.seq (.seq (.seq (.assign "$lhs51" (.local "end@5014"))
 (.assign "$rhs52" (.lit (.bits .w64 2))))
 (.seq (.guard (.safe .sub .unsigned (.local "$lhs51") (.local "$rhs52") (0) (9007199254740991)) ⟨"scan.lsr", 168, 17, []⟩ "E_OVERFLOW")
 (.assign "$index53" (.binary .sub .unsigned (.local "$lhs51") (.local "$rhs52")))))
 (.seq (.seq (.guard (.binary .lt .unsigned (.local "$index53") (.len "b")) ⟨"scan.lsr", 168, 15, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField54" "b" (.local "$index53") "value" (.guard ⟨"scan.lsr", 168, 15, []⟩ "E_INDEX_OUT_OF_RANGE")))
 (.seq (.assign "$initializer55" (.local "$loadField54"))
 (.seq (.assign "d@5399" (.local "$initializer55"))
 (.ite (.seq (.seq (.seq (.seq (.assign "$equalityLeft56" (.local "a@5374"))
 (.assign "$equalityRight57" (.lit (.bits .w8 225))))
 (.seq (.assign "$shortCircuitLeft58" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft56") (.local "$equalityRight57"))))
 (.assign "$shortCircuitResult59" (.local "$shortCircuitLeft58"))))
 (.seq (.seq (.ite .skip (.local "$shortCircuitLeft58") (.seq (.assign "$equalityLeft60" (.local "d@5399"))
 (.seq (.assign "$equalityRight61" (.lit (.bits .w8 154)))
 (.assign "$shortCircuitResult59" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft60") (.local "$equalityRight61")))))) .skip)
 (.assign "$shortCircuitLeft62" (.local "$shortCircuitResult59")))
 (.seq (.assign "$shortCircuitResult63" (.local "$shortCircuitLeft62"))
 (.ite .skip (.local "$shortCircuitLeft62") (.seq (.assign "$equalityLeft64" (.local "c@5140"))
 (.seq (.assign "$equalityRight65" (.lit (.bits .w8 128)))
 (.assign "$shortCircuitResult63" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft64") (.local "$equalityRight65")))))) .skip))))
 (.seq (.seq (.seq (.assign "$shortCircuitLeft66" (.local "$shortCircuitResult63"))
 (.assign "$shortCircuitResult67" (.local "$shortCircuitLeft66")))
 (.seq (.ite .skip (.local "$shortCircuitLeft66") .skip (.seq (.seq (.seq (.assign "$equalityLeft68" (.local "a@5374"))
 (.assign "$equalityRight69" (.lit (.bits .w8 226))))
 (.seq (.assign "$shortCircuitLeft70" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft68") (.local "$equalityRight69"))))
 (.assign "$shortCircuitResult71" (.local "$shortCircuitLeft70"))))
 (.seq (.seq (.ite .skip (.local "$shortCircuitLeft70") (.seq (.assign "$equalityLeft72" (.local "d@5399"))
 (.seq (.assign "$equalityRight73" (.lit (.bits .w8 128)))
 (.assign "$shortCircuitResult71" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft72") (.local "$equalityRight73")))))) .skip)
 (.assign "$shortCircuitLeft74" (.local "$shortCircuitResult71")))
 (.seq (.assign "$shortCircuitResult75" (.local "$shortCircuitLeft74"))
 (.seq (.ite .skip (.local "$shortCircuitLeft74") (.seq (.seq (.seq (.assign "$lhs76" (.local "c@5140"))
 (.seq (.assign "$rhs77" (.lit (.bits .w8 128)))
 (.assign "$shortCircuitLeft78" (.binary .ge .unsigned (.local "$lhs76") (.local "$rhs77")))))
 (.seq (.seq (.assign "$shortCircuitResult79" (.local "$shortCircuitLeft78"))
 (.ite .skip (.local "$shortCircuitLeft78") (.seq (.assign "$lhs80" (.local "c@5140"))
 (.seq (.assign "$rhs81" (.lit (.bits .w8 138)))
 (.assign "$shortCircuitResult79" (.binary .le .unsigned (.local "$lhs80") (.local "$rhs81"))))) .skip))
 (.seq (.assign "$shortCircuitLeft82" (.local "$shortCircuitResult79"))
 (.assign "$shortCircuitResult83" (.local "$shortCircuitLeft82")))))
 (.seq (.seq (.seq (.ite .skip (.local "$shortCircuitLeft82") .skip (.seq (.assign "$equalityLeft84" (.local "c@5140"))
 (.seq (.assign "$equalityRight85" (.lit (.bits .w8 168)))
 (.assign "$shortCircuitResult83" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft84") (.local "$equalityRight85")))))))
 (.assign "$shortCircuitLeft86" (.local "$shortCircuitResult83")))
 (.seq (.assign "$shortCircuitResult87" (.local "$shortCircuitLeft86"))
 (.ite .skip (.local "$shortCircuitLeft86") .skip (.seq (.assign "$equalityLeft88" (.local "c@5140"))
 (.seq (.assign "$equalityRight89" (.lit (.bits .w8 169)))
 (.assign "$shortCircuitResult87" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft88") (.local "$equalityRight89")))))))))
 (.seq (.seq (.assign "$shortCircuitLeft90" (.local "$shortCircuitResult87"))
 (.assign "$shortCircuitResult91" (.local "$shortCircuitLeft90")))
 (.seq (.ite .skip (.local "$shortCircuitLeft90") .skip (.seq (.assign "$equalityLeft92" (.local "c@5140"))
 (.seq (.assign "$equalityRight93" (.lit (.bits .w8 175)))
 (.assign "$shortCircuitResult91" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft92") (.local "$equalityRight93")))))))
 (.assign "$shortCircuitResult75" (.local "$shortCircuitResult91")))))) .skip)
 (.assign "$shortCircuitResult67" (.local "$shortCircuitResult75")))))))
 (.assign "$shortCircuitLeft94" (.local "$shortCircuitResult67"))))
 (.seq (.seq (.assign "$shortCircuitResult95" (.local "$shortCircuitLeft94"))
 (.ite .skip (.local "$shortCircuitLeft94") .skip (.seq (.seq (.seq (.assign "$equalityLeft96" (.local "a@5374"))
 (.assign "$equalityRight97" (.lit (.bits .w8 226))))
 (.seq (.assign "$shortCircuitLeft98" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft96") (.local "$equalityRight97"))))
 (.assign "$shortCircuitResult99" (.local "$shortCircuitLeft98"))))
 (.seq (.seq (.ite .skip (.local "$shortCircuitLeft98") (.seq (.assign "$equalityLeft100" (.local "d@5399"))
 (.seq (.assign "$equalityRight101" (.lit (.bits .w8 129)))
 (.assign "$shortCircuitResult99" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft100") (.local "$equalityRight101")))))) .skip)
 (.assign "$shortCircuitLeft102" (.local "$shortCircuitResult99")))
 (.seq (.assign "$shortCircuitResult103" (.local "$shortCircuitLeft102"))
 (.seq (.ite .skip (.local "$shortCircuitLeft102") (.seq (.assign "$equalityLeft104" (.local "c@5140"))
 (.seq (.assign "$equalityRight105" (.lit (.bits .w8 159)))
 (.assign "$shortCircuitResult103" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft104") (.local "$equalityRight105")))))) .skip)
 (.assign "$shortCircuitResult95" (.local "$shortCircuitResult103"))))))))
 (.seq (.assign "$shortCircuitLeft106" (.local "$shortCircuitResult95"))
 (.seq (.assign "$shortCircuitResult107" (.local "$shortCircuitLeft106"))
 (.ite .skip (.local "$shortCircuitLeft106") .skip (.seq (.seq (.seq (.assign "$equalityLeft108" (.local "a@5374"))
 (.assign "$equalityRight109" (.lit (.bits .w8 227))))
 (.seq (.assign "$shortCircuitLeft110" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft108") (.local "$equalityRight109"))))
 (.assign "$shortCircuitResult111" (.local "$shortCircuitLeft110"))))
 (.seq (.seq (.ite .skip (.local "$shortCircuitLeft110") (.seq (.assign "$equalityLeft112" (.local "d@5399"))
 (.seq (.assign "$equalityRight113" (.lit (.bits .w8 128)))
 (.assign "$shortCircuitResult111" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft112") (.local "$equalityRight113")))))) .skip)
 (.assign "$shortCircuitLeft114" (.local "$shortCircuitResult111")))
 (.seq (.assign "$shortCircuitResult115" (.local "$shortCircuitLeft114"))
 (.seq (.ite .skip (.local "$shortCircuitLeft114") (.seq (.assign "$equalityLeft116" (.local "c@5140"))
 (.seq (.assign "$equalityRight117" (.lit (.bits .w8 128)))
 (.assign "$shortCircuitResult115" (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft116") (.local "$equalityRight117")))))) .skip)
 (.assign "$shortCircuitResult107" (.local "$shortCircuitResult115")))))))))))) (.local "$shortCircuitResult107") (.seq (.seq (.assign "$compoundPlace118" (.local "end@5014"))
 (.assign "$assignmentRhs119" (.lit (.bits .w64 3))))
 (.seq (.guard (.safe .sub .unsigned (.local "$compoundPlace118") (.local "$assignmentRhs119") (0) (9007199254740991)) ⟨"scan.lsr", 172, 9, []⟩ "E_OVERFLOW")
 (.seq (.assign "end@5014" (.binary .sub .unsigned (.local "$compoundPlace118") (.local "$assignmentRhs119")))
 .continueLoop))) .skip)))))) .skip)

def trimmedAfterCode : Stmt := (.ret [(.local "end@5014")])

@[simp] theorem trimmed_decl_000 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "begin@4967") =
      some ⟨"begin@4967", (.int .w64 .unsigned .size), "begin@4967"⟩ := rfl

@[simp] theorem trimmed_decl_001 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "finish@4980") =
      some ⟨"finish@4980", (.int .w64 .unsigned .size), "finish@4980"⟩ := rfl

@[simp] theorem trimmed_decl_002 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$initializer0") =
      some ⟨"$initializer0", (.int .w64 .unsigned .size), "$initializer0"⟩ := rfl

@[simp] theorem trimmed_decl_003 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "end@5014") =
      some ⟨"end@5014", (.int .w64 .unsigned .size), "end@5014"⟩ := rfl

@[simp] theorem trimmed_decl_004 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs1") =
      some ⟨"$lhs1", (.int .w64 .unsigned .size), "$lhs1"⟩ := rfl

@[simp] theorem trimmed_decl_005 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs2") =
      some ⟨"$rhs2", (.int .w64 .unsigned .size), "$rhs2"⟩ := rfl

@[simp] theorem trimmed_decl_006 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs3") =
      some ⟨"$lhs3", (.int .w64 .unsigned .size), "$lhs3"⟩ := rfl

@[simp] theorem trimmed_decl_007 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs4") =
      some ⟨"$rhs4", (.int .w64 .unsigned .size), "$rhs4"⟩ := rfl

@[simp] theorem trimmed_decl_008 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$index5") =
      some ⟨"$index5", (.int .w64 .unsigned .size), "$index5"⟩ := rfl

@[simp] theorem trimmed_decl_009 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$loadField6") =
      some ⟨"$loadField6", (.int .w8 .unsigned .machine), "$loadField6"⟩ := rfl

@[simp] theorem trimmed_decl_010 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$initializer7") =
      some ⟨"$initializer7", (.int .w8 .unsigned .machine), "$initializer7"⟩ := rfl

@[simp] theorem trimmed_decl_011 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "c@5140") =
      some ⟨"c@5140", (.int .w8 .unsigned .machine), "c@5140"⟩ := rfl

@[simp] theorem trimmed_decl_012 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft8") =
      some ⟨"$equalityLeft8", (.int .w8 .unsigned .machine), "$equalityLeft8"⟩ := rfl

@[simp] theorem trimmed_decl_013 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight9") =
      some ⟨"$equalityRight9", (.int .w8 .unsigned .machine), "$equalityRight9"⟩ := rfl

@[simp] theorem trimmed_decl_014 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft10") =
      some ⟨"$shortCircuitLeft10", .bool, "$shortCircuitLeft10"⟩ := rfl

@[simp] theorem trimmed_decl_015 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult11") =
      some ⟨"$shortCircuitResult11", .bool, "$shortCircuitResult11"⟩ := rfl

@[simp] theorem trimmed_decl_016 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs12") =
      some ⟨"$lhs12", (.int .w8 .unsigned .machine), "$lhs12"⟩ := rfl

@[simp] theorem trimmed_decl_017 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs13") =
      some ⟨"$rhs13", (.int .w8 .unsigned .machine), "$rhs13"⟩ := rfl

@[simp] theorem trimmed_decl_018 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft14") =
      some ⟨"$shortCircuitLeft14", .bool, "$shortCircuitLeft14"⟩ := rfl

@[simp] theorem trimmed_decl_019 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult15") =
      some ⟨"$shortCircuitResult15", .bool, "$shortCircuitResult15"⟩ := rfl

@[simp] theorem trimmed_decl_020 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs16") =
      some ⟨"$lhs16", (.int .w8 .unsigned .machine), "$lhs16"⟩ := rfl

@[simp] theorem trimmed_decl_021 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs17") =
      some ⟨"$rhs17", (.int .w8 .unsigned .machine), "$rhs17"⟩ := rfl

@[simp] theorem trimmed_decl_022 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$compoundPlace18") =
      some ⟨"$compoundPlace18", (.int .w64 .unsigned .size), "$compoundPlace18"⟩ := rfl

@[simp] theorem trimmed_decl_023 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$assignmentRhs19") =
      some ⟨"$assignmentRhs19", (.int .w64 .unsigned .size), "$assignmentRhs19"⟩ := rfl

@[simp] theorem trimmed_decl_024 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs20") =
      some ⟨"$lhs20", (.int .w64 .unsigned .size), "$lhs20"⟩ := rfl

@[simp] theorem trimmed_decl_025 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs21") =
      some ⟨"$lhs21", (.int .w64 .unsigned .size), "$lhs21"⟩ := rfl

@[simp] theorem trimmed_decl_026 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs22") =
      some ⟨"$rhs22", (.int .w64 .unsigned .size), "$rhs22"⟩ := rfl

@[simp] theorem trimmed_decl_027 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs23") =
      some ⟨"$rhs23", (.int .w64 .unsigned .size), "$rhs23"⟩ := rfl

@[simp] theorem trimmed_decl_028 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft24") =
      some ⟨"$shortCircuitLeft24", .bool, "$shortCircuitLeft24"⟩ := rfl

@[simp] theorem trimmed_decl_029 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult25") =
      some ⟨"$shortCircuitResult25", .bool, "$shortCircuitResult25"⟩ := rfl

@[simp] theorem trimmed_decl_030 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs26") =
      some ⟨"$lhs26", (.int .w64 .unsigned .size), "$lhs26"⟩ := rfl

@[simp] theorem trimmed_decl_031 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs27") =
      some ⟨"$rhs27", (.int .w64 .unsigned .size), "$rhs27"⟩ := rfl

@[simp] theorem trimmed_decl_032 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$index28") =
      some ⟨"$index28", (.int .w64 .unsigned .size), "$index28"⟩ := rfl

@[simp] theorem trimmed_decl_033 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$loadField29") =
      some ⟨"$loadField29", (.int .w8 .unsigned .machine), "$loadField29"⟩ := rfl

@[simp] theorem trimmed_decl_034 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft30") =
      some ⟨"$equalityLeft30", (.int .w8 .unsigned .machine), "$equalityLeft30"⟩ := rfl

@[simp] theorem trimmed_decl_035 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight31") =
      some ⟨"$equalityRight31", (.int .w8 .unsigned .machine), "$equalityRight31"⟩ := rfl

@[simp] theorem trimmed_decl_036 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft32") =
      some ⟨"$shortCircuitLeft32", .bool, "$shortCircuitLeft32"⟩ := rfl

@[simp] theorem trimmed_decl_037 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult33") =
      some ⟨"$shortCircuitResult33", .bool, "$shortCircuitResult33"⟩ := rfl

@[simp] theorem trimmed_decl_038 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft34") =
      some ⟨"$equalityLeft34", (.int .w8 .unsigned .machine), "$equalityLeft34"⟩ := rfl

@[simp] theorem trimmed_decl_039 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight35") =
      some ⟨"$equalityRight35", (.int .w8 .unsigned .machine), "$equalityRight35"⟩ := rfl

@[simp] theorem trimmed_decl_040 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft36") =
      some ⟨"$shortCircuitLeft36", .bool, "$shortCircuitLeft36"⟩ := rfl

@[simp] theorem trimmed_decl_041 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult37") =
      some ⟨"$shortCircuitResult37", .bool, "$shortCircuitResult37"⟩ := rfl

@[simp] theorem trimmed_decl_042 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft38") =
      some ⟨"$equalityLeft38", (.int .w8 .unsigned .machine), "$equalityLeft38"⟩ := rfl

@[simp] theorem trimmed_decl_043 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight39") =
      some ⟨"$equalityRight39", (.int .w8 .unsigned .machine), "$equalityRight39"⟩ := rfl

@[simp] theorem trimmed_decl_044 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$compoundPlace40") =
      some ⟨"$compoundPlace40", (.int .w64 .unsigned .size), "$compoundPlace40"⟩ := rfl

@[simp] theorem trimmed_decl_045 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$assignmentRhs41") =
      some ⟨"$assignmentRhs41", (.int .w64 .unsigned .size), "$assignmentRhs41"⟩ := rfl

@[simp] theorem trimmed_decl_046 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs42") =
      some ⟨"$lhs42", (.int .w64 .unsigned .size), "$lhs42"⟩ := rfl

@[simp] theorem trimmed_decl_047 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs43") =
      some ⟨"$lhs43", (.int .w64 .unsigned .size), "$lhs43"⟩ := rfl

@[simp] theorem trimmed_decl_048 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs44") =
      some ⟨"$rhs44", (.int .w64 .unsigned .size), "$rhs44"⟩ := rfl

@[simp] theorem trimmed_decl_049 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs45") =
      some ⟨"$rhs45", (.int .w64 .unsigned .size), "$rhs45"⟩ := rfl

@[simp] theorem trimmed_decl_050 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs46") =
      some ⟨"$lhs46", (.int .w64 .unsigned .size), "$lhs46"⟩ := rfl

@[simp] theorem trimmed_decl_051 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs47") =
      some ⟨"$rhs47", (.int .w64 .unsigned .size), "$rhs47"⟩ := rfl

@[simp] theorem trimmed_decl_052 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$index48") =
      some ⟨"$index48", (.int .w64 .unsigned .size), "$index48"⟩ := rfl

@[simp] theorem trimmed_decl_053 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$loadField49") =
      some ⟨"$loadField49", (.int .w8 .unsigned .machine), "$loadField49"⟩ := rfl

@[simp] theorem trimmed_decl_054 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$initializer50") =
      some ⟨"$initializer50", (.int .w8 .unsigned .machine), "$initializer50"⟩ := rfl

@[simp] theorem trimmed_decl_055 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "a@5374") =
      some ⟨"a@5374", (.int .w8 .unsigned .machine), "a@5374"⟩ := rfl

@[simp] theorem trimmed_decl_056 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs51") =
      some ⟨"$lhs51", (.int .w64 .unsigned .size), "$lhs51"⟩ := rfl

@[simp] theorem trimmed_decl_057 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs52") =
      some ⟨"$rhs52", (.int .w64 .unsigned .size), "$rhs52"⟩ := rfl

@[simp] theorem trimmed_decl_058 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$index53") =
      some ⟨"$index53", (.int .w64 .unsigned .size), "$index53"⟩ := rfl

@[simp] theorem trimmed_decl_059 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$loadField54") =
      some ⟨"$loadField54", (.int .w8 .unsigned .machine), "$loadField54"⟩ := rfl

@[simp] theorem trimmed_decl_060 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$initializer55") =
      some ⟨"$initializer55", (.int .w8 .unsigned .machine), "$initializer55"⟩ := rfl

@[simp] theorem trimmed_decl_061 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "d@5399") =
      some ⟨"d@5399", (.int .w8 .unsigned .machine), "d@5399"⟩ := rfl

@[simp] theorem trimmed_decl_062 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft56") =
      some ⟨"$equalityLeft56", (.int .w8 .unsigned .machine), "$equalityLeft56"⟩ := rfl

@[simp] theorem trimmed_decl_063 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight57") =
      some ⟨"$equalityRight57", (.int .w8 .unsigned .machine), "$equalityRight57"⟩ := rfl

@[simp] theorem trimmed_decl_064 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft58") =
      some ⟨"$shortCircuitLeft58", .bool, "$shortCircuitLeft58"⟩ := rfl

@[simp] theorem trimmed_decl_065 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult59") =
      some ⟨"$shortCircuitResult59", .bool, "$shortCircuitResult59"⟩ := rfl

@[simp] theorem trimmed_decl_066 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft60") =
      some ⟨"$equalityLeft60", (.int .w8 .unsigned .machine), "$equalityLeft60"⟩ := rfl

@[simp] theorem trimmed_decl_067 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight61") =
      some ⟨"$equalityRight61", (.int .w8 .unsigned .machine), "$equalityRight61"⟩ := rfl

@[simp] theorem trimmed_decl_068 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft62") =
      some ⟨"$shortCircuitLeft62", .bool, "$shortCircuitLeft62"⟩ := rfl

@[simp] theorem trimmed_decl_069 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult63") =
      some ⟨"$shortCircuitResult63", .bool, "$shortCircuitResult63"⟩ := rfl

@[simp] theorem trimmed_decl_070 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft64") =
      some ⟨"$equalityLeft64", (.int .w8 .unsigned .machine), "$equalityLeft64"⟩ := rfl

@[simp] theorem trimmed_decl_071 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight65") =
      some ⟨"$equalityRight65", (.int .w8 .unsigned .machine), "$equalityRight65"⟩ := rfl

@[simp] theorem trimmed_decl_072 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft66") =
      some ⟨"$shortCircuitLeft66", .bool, "$shortCircuitLeft66"⟩ := rfl

@[simp] theorem trimmed_decl_073 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult67") =
      some ⟨"$shortCircuitResult67", .bool, "$shortCircuitResult67"⟩ := rfl

@[simp] theorem trimmed_decl_074 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft68") =
      some ⟨"$equalityLeft68", (.int .w8 .unsigned .machine), "$equalityLeft68"⟩ := rfl

@[simp] theorem trimmed_decl_075 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight69") =
      some ⟨"$equalityRight69", (.int .w8 .unsigned .machine), "$equalityRight69"⟩ := rfl

@[simp] theorem trimmed_decl_076 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft70") =
      some ⟨"$shortCircuitLeft70", .bool, "$shortCircuitLeft70"⟩ := rfl

@[simp] theorem trimmed_decl_077 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult71") =
      some ⟨"$shortCircuitResult71", .bool, "$shortCircuitResult71"⟩ := rfl

@[simp] theorem trimmed_decl_078 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft72") =
      some ⟨"$equalityLeft72", (.int .w8 .unsigned .machine), "$equalityLeft72"⟩ := rfl

@[simp] theorem trimmed_decl_079 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight73") =
      some ⟨"$equalityRight73", (.int .w8 .unsigned .machine), "$equalityRight73"⟩ := rfl

@[simp] theorem trimmed_decl_080 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft74") =
      some ⟨"$shortCircuitLeft74", .bool, "$shortCircuitLeft74"⟩ := rfl

@[simp] theorem trimmed_decl_081 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult75") =
      some ⟨"$shortCircuitResult75", .bool, "$shortCircuitResult75"⟩ := rfl

@[simp] theorem trimmed_decl_082 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs76") =
      some ⟨"$lhs76", (.int .w8 .unsigned .machine), "$lhs76"⟩ := rfl

@[simp] theorem trimmed_decl_083 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs77") =
      some ⟨"$rhs77", (.int .w8 .unsigned .machine), "$rhs77"⟩ := rfl

@[simp] theorem trimmed_decl_084 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft78") =
      some ⟨"$shortCircuitLeft78", .bool, "$shortCircuitLeft78"⟩ := rfl

@[simp] theorem trimmed_decl_085 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult79") =
      some ⟨"$shortCircuitResult79", .bool, "$shortCircuitResult79"⟩ := rfl

@[simp] theorem trimmed_decl_086 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$lhs80") =
      some ⟨"$lhs80", (.int .w8 .unsigned .machine), "$lhs80"⟩ := rfl

@[simp] theorem trimmed_decl_087 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$rhs81") =
      some ⟨"$rhs81", (.int .w8 .unsigned .machine), "$rhs81"⟩ := rfl

@[simp] theorem trimmed_decl_088 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft82") =
      some ⟨"$shortCircuitLeft82", .bool, "$shortCircuitLeft82"⟩ := rfl

@[simp] theorem trimmed_decl_089 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult83") =
      some ⟨"$shortCircuitResult83", .bool, "$shortCircuitResult83"⟩ := rfl

@[simp] theorem trimmed_decl_090 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft84") =
      some ⟨"$equalityLeft84", (.int .w8 .unsigned .machine), "$equalityLeft84"⟩ := rfl

@[simp] theorem trimmed_decl_091 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight85") =
      some ⟨"$equalityRight85", (.int .w8 .unsigned .machine), "$equalityRight85"⟩ := rfl

@[simp] theorem trimmed_decl_092 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft86") =
      some ⟨"$shortCircuitLeft86", .bool, "$shortCircuitLeft86"⟩ := rfl

@[simp] theorem trimmed_decl_093 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult87") =
      some ⟨"$shortCircuitResult87", .bool, "$shortCircuitResult87"⟩ := rfl

@[simp] theorem trimmed_decl_094 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft88") =
      some ⟨"$equalityLeft88", (.int .w8 .unsigned .machine), "$equalityLeft88"⟩ := rfl

@[simp] theorem trimmed_decl_095 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight89") =
      some ⟨"$equalityRight89", (.int .w8 .unsigned .machine), "$equalityRight89"⟩ := rfl

@[simp] theorem trimmed_decl_096 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft90") =
      some ⟨"$shortCircuitLeft90", .bool, "$shortCircuitLeft90"⟩ := rfl

@[simp] theorem trimmed_decl_097 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult91") =
      some ⟨"$shortCircuitResult91", .bool, "$shortCircuitResult91"⟩ := rfl

@[simp] theorem trimmed_decl_098 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft92") =
      some ⟨"$equalityLeft92", (.int .w8 .unsigned .machine), "$equalityLeft92"⟩ := rfl

@[simp] theorem trimmed_decl_099 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight93") =
      some ⟨"$equalityRight93", (.int .w8 .unsigned .machine), "$equalityRight93"⟩ := rfl

@[simp] theorem trimmed_decl_100 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft94") =
      some ⟨"$shortCircuitLeft94", .bool, "$shortCircuitLeft94"⟩ := rfl

@[simp] theorem trimmed_decl_101 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult95") =
      some ⟨"$shortCircuitResult95", .bool, "$shortCircuitResult95"⟩ := rfl

@[simp] theorem trimmed_decl_102 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft96") =
      some ⟨"$equalityLeft96", (.int .w8 .unsigned .machine), "$equalityLeft96"⟩ := rfl

@[simp] theorem trimmed_decl_103 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight97") =
      some ⟨"$equalityRight97", (.int .w8 .unsigned .machine), "$equalityRight97"⟩ := rfl

@[simp] theorem trimmed_decl_104 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft98") =
      some ⟨"$shortCircuitLeft98", .bool, "$shortCircuitLeft98"⟩ := rfl

@[simp] theorem trimmed_decl_105 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult99") =
      some ⟨"$shortCircuitResult99", .bool, "$shortCircuitResult99"⟩ := rfl

@[simp] theorem trimmed_decl_106 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft100") =
      some ⟨"$equalityLeft100", (.int .w8 .unsigned .machine), "$equalityLeft100"⟩ := rfl

@[simp] theorem trimmed_decl_107 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight101") =
      some ⟨"$equalityRight101", (.int .w8 .unsigned .machine), "$equalityRight101"⟩ := rfl

@[simp] theorem trimmed_decl_108 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft102") =
      some ⟨"$shortCircuitLeft102", .bool, "$shortCircuitLeft102"⟩ := rfl

@[simp] theorem trimmed_decl_109 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult103") =
      some ⟨"$shortCircuitResult103", .bool, "$shortCircuitResult103"⟩ := rfl

@[simp] theorem trimmed_decl_110 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft104") =
      some ⟨"$equalityLeft104", (.int .w8 .unsigned .machine), "$equalityLeft104"⟩ := rfl

@[simp] theorem trimmed_decl_111 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight105") =
      some ⟨"$equalityRight105", (.int .w8 .unsigned .machine), "$equalityRight105"⟩ := rfl

@[simp] theorem trimmed_decl_112 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft106") =
      some ⟨"$shortCircuitLeft106", .bool, "$shortCircuitLeft106"⟩ := rfl

@[simp] theorem trimmed_decl_113 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult107") =
      some ⟨"$shortCircuitResult107", .bool, "$shortCircuitResult107"⟩ := rfl

@[simp] theorem trimmed_decl_114 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft108") =
      some ⟨"$equalityLeft108", (.int .w8 .unsigned .machine), "$equalityLeft108"⟩ := rfl

@[simp] theorem trimmed_decl_115 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight109") =
      some ⟨"$equalityRight109", (.int .w8 .unsigned .machine), "$equalityRight109"⟩ := rfl

@[simp] theorem trimmed_decl_116 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft110") =
      some ⟨"$shortCircuitLeft110", .bool, "$shortCircuitLeft110"⟩ := rfl

@[simp] theorem trimmed_decl_117 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult111") =
      some ⟨"$shortCircuitResult111", .bool, "$shortCircuitResult111"⟩ := rfl

@[simp] theorem trimmed_decl_118 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft112") =
      some ⟨"$equalityLeft112", (.int .w8 .unsigned .machine), "$equalityLeft112"⟩ := rfl

@[simp] theorem trimmed_decl_119 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight113") =
      some ⟨"$equalityRight113", (.int .w8 .unsigned .machine), "$equalityRight113"⟩ := rfl

@[simp] theorem trimmed_decl_120 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitLeft114") =
      some ⟨"$shortCircuitLeft114", .bool, "$shortCircuitLeft114"⟩ := rfl

@[simp] theorem trimmed_decl_121 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$shortCircuitResult115") =
      some ⟨"$shortCircuitResult115", .bool, "$shortCircuitResult115"⟩ := rfl

@[simp] theorem trimmed_decl_122 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityLeft116") =
      some ⟨"$equalityLeft116", (.int .w8 .unsigned .machine), "$equalityLeft116"⟩ := rfl

@[simp] theorem trimmed_decl_123 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$equalityRight117") =
      some ⟨"$equalityRight117", (.int .w8 .unsigned .machine), "$equalityRight117"⟩ := rfl

@[simp] theorem trimmed_decl_124 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$compoundPlace118") =
      some ⟨"$compoundPlace118", (.int .w64 .unsigned .size), "$compoundPlace118"⟩ := rfl

@[simp] theorem trimmed_decl_125 :
    LaserFragment.fn_950.locals.find? (fun d => d.name == "$assignmentRhs119") =
      some ⟨"$assignmentRhs119", (.int .w64 .unsigned .size), "$assignmentRhs119"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.Simple
