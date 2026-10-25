import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteChecks

/-!
[observed] A small frozen-body certificate and its destination declarations.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — bounded kernel reductions of the quote body.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

def quoteBodyCode : Stmt :=
(.seq
(.seq
(.seq (.assign "$index215" (.local "i@1393")) (.guard (.binary .lt .unsigned (.local "$index215") (.len "b")) ⟨"lexer.lsr", 118, 18, []⟩ "E_INDEX_OUT_OF_RANGE"))
(.seq (.load "$loadField216" "b" (.local "$index215") "value" (.guard ⟨"lexer.lsr", 118, 18, []⟩ "E_INDEX_OUT_OF_RANGE"))
(.seq (.assign "$initializer217" (.local "$loadField216")) (.assign "ch@2939" (.local "$initializer217")))))
(.seq
(.seq (.assign "$compoundPlace218" (.local "i@1393"))
(.seq (.assign "$assignmentRhs219" (.lit (.bits .w64 1))) (.guard (.safe .add .unsigned (.local "$compoundPlace218") (.local "$assignmentRhs219") (0) (9007199254740991)) ⟨"lexer.lsr", 119, 9, []⟩ "E_OVERFLOW")))
(.seq (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace218") (.local "$assignmentRhs219")))
(.seq
(.ite
(.seq (.assign "$equalityLeft220" (.local "ch@2939")) (.assign "$equalityRight221" (.lit (.bits .w8 34)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft220") (.local "$equalityRight221")))
(.seq (.assign "$assignmentRhs222" (.lit (.bool true)))
(.seq (.assign "closed@2835" (.local "$assignmentRhs222")) .breakLoop)) .skip)
(.ite
(.seq (.assign "$equalityLeft223" (.local "ch@2939")) (.assign "$equalityRight224" (.lit (.bits .w8 92)))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft223") (.local "$equalityRight224")))
(.seq
(.seq
(.seq
(.ite
(.seq (.assign "$equalityLeft225" (.local "i@1393")) (.assign "$equalityRight226" (.local "end@1289"))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft225") (.local "$equalityRight226"))) (.ret [ (.lit (.bits .w32 4)) ]) .skip) (.assign "$index227" (.local "i@1393")))
(.seq (.guard (.binary .lt .unsigned (.local "$index227") (.len "b")) ⟨"lexer.lsr", 128, 25, []⟩ "E_INDEX_OUT_OF_RANGE")
(.seq (.load "$loadField228" "b" (.local "$index227") "value" (.guard ⟨"lexer.lsr", 128, 25, []⟩ "E_INDEX_OUT_OF_RANGE")) (.assign "$initializer229" (.local "$loadField228")))))
(.seq
(.seq (.assign "escaped@3129" (.local "$initializer229"))
(.seq (.assign "$compoundPlace230" (.local "i@1393")) (.assign "$assignmentRhs231" (.lit (.bits .w64 1)))))
(.seq (.guard (.safe .add .unsigned (.local "$compoundPlace230") (.local "$assignmentRhs231") (0) (9007199254740991)) ⟨"lexer.lsr", 129, 11, []⟩ "E_OVERFLOW")
(.seq (.assign "i@1393" (.binary .add .unsigned (.local "$compoundPlace230") (.local "$assignmentRhs231")))
(.ite
(.seq
(.seq
(.seq
(.seq (.assign "$equalityLeft232" (.local "escaped@3129")) (.assign "$equalityRight233" (.lit (.bits .w8 110))))
(.seq (.assign "$shortCircuitLeft234" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft232") (.local "$equalityRight233"))))) (.assign "$shortCircuitResult235" (.local "$shortCircuitLeft234"))))
(.seq
(.seq
(.ite .skip (.local "$shortCircuitLeft234")
(.seq (.assign "$equalityLeft236" (.local "escaped@3129"))
(.seq (.assign "$equalityRight237" (.lit (.bits .w8 116))) (.assign "$shortCircuitResult235" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft236") (.local "$equalityRight237"))))))) .skip) (.assign "$shortCircuitLeft238" (.local "$shortCircuitResult235")))
(.seq (.assign "$shortCircuitResult239" (.local "$shortCircuitLeft238"))
(.ite .skip (.local "$shortCircuitLeft238")
(.seq (.assign "$equalityLeft240" (.local "escaped@3129"))
(.seq (.assign "$equalityRight241" (.lit (.bits .w8 34))) (.assign "$shortCircuitResult239" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft240") (.local "$equalityRight241"))))))) .skip))))
(.seq
(.seq
(.seq (.assign "$shortCircuitLeft242" (.local "$shortCircuitResult239")) (.assign "$shortCircuitResult243" (.local "$shortCircuitLeft242")))
(.seq
(.ite .skip (.local "$shortCircuitLeft242")
(.seq (.assign "$equalityLeft244" (.local "escaped@3129"))
(.seq (.assign "$equalityRight245" (.lit (.bits .w8 92))) (.assign "$shortCircuitResult243" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft244") (.local "$equalityRight245"))))))) .skip) (.assign "$shortCircuitLeft246" (.local "$shortCircuitResult243"))))
(.seq
(.seq (.assign "$shortCircuitResult247" (.local "$shortCircuitLeft246"))
(.ite .skip (.local "$shortCircuitLeft246")
(.seq (.assign "$equalityLeft248" (.local "escaped@3129"))
(.seq (.assign "$equalityRight249" (.lit (.bits .w8 96))) (.assign "$shortCircuitResult247" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft248") (.local "$equalityRight249"))))))) .skip))
(.seq (.assign "$shortCircuitLeft250" (.local "$shortCircuitResult247"))
(.seq (.assign "$shortCircuitResult251" (.local "$shortCircuitLeft250"))
(.ite .skip (.local "$shortCircuitLeft250")
(.seq (.assign "$equalityLeft252" (.local "escaped@3129"))
(.seq (.assign "$equalityRight253" (.lit (.bits .w8 36))) (.assign "$shortCircuitResult251" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft252") (.local "$equalityRight253"))))))) .skip)))))) (.local "$shortCircuitResult251") (.ret [ (.lit (.bits .w32 4)) ]) .skip))))) .skip)))))

theorem quote_body_code : quoteBody = quoteBodyCode := rfl

theorem quote_decl_0 : LaserFragment.fn_934.locals.find? (·.name == "$index215") =
    some ⟨"$index215",(.int .w64 .unsigned .size),"$index215"⟩ := rfl
theorem quote_decl_1 : LaserFragment.fn_934.locals.find? (·.name == "$loadField216") =
    some ⟨"$loadField216",(.int .w8 .unsigned .machine),"$loadField216"⟩ := rfl
theorem quote_decl_2 : LaserFragment.fn_934.locals.find? (·.name == "$initializer217") =
    some ⟨"$initializer217",(.int .w8 .unsigned .machine),"$initializer217"⟩ := rfl
theorem quote_decl_3 : LaserFragment.fn_934.locals.find? (·.name == "ch@2939") =
    some ⟨"ch@2939",(.int .w8 .unsigned .machine),"ch@2939"⟩ := rfl
theorem quote_decl_4 : LaserFragment.fn_934.locals.find? (·.name == "$compoundPlace218") =
    some ⟨"$compoundPlace218",(.int .w64 .unsigned .size),"$compoundPlace218"⟩ := rfl
theorem quote_decl_5 : LaserFragment.fn_934.locals.find? (·.name == "$assignmentRhs219") =
    some ⟨"$assignmentRhs219",(.int .w64 .unsigned .size),"$assignmentRhs219"⟩ := rfl
theorem quote_decl_6 : LaserFragment.fn_934.locals.find? (·.name == "i@1393") =
    some ⟨"i@1393",(.int .w64 .unsigned .size),"i@1393"⟩ := rfl
theorem quote_decl_7 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft220") =
    some ⟨"$equalityLeft220",(.int .w8 .unsigned .machine),"$equalityLeft220"⟩ := rfl
theorem quote_decl_8 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight221") =
    some ⟨"$equalityRight221",(.int .w8 .unsigned .machine),"$equalityRight221"⟩ := rfl
theorem quote_decl_9 : LaserFragment.fn_934.locals.find? (·.name == "$assignmentRhs222") =
    some ⟨"$assignmentRhs222",.bool,"$assignmentRhs222"⟩ := rfl
theorem quote_decl_10 : LaserFragment.fn_934.locals.find? (·.name == "closed@2835") =
    some ⟨"closed@2835",.bool,"closed@2835"⟩ := rfl
theorem quote_decl_11 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft223") =
    some ⟨"$equalityLeft223",(.int .w8 .unsigned .machine),"$equalityLeft223"⟩ := rfl
theorem quote_decl_12 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight224") =
    some ⟨"$equalityRight224",(.int .w8 .unsigned .machine),"$equalityRight224"⟩ := rfl
theorem quote_decl_13 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft225") =
    some ⟨"$equalityLeft225",(.int .w64 .unsigned .size),"$equalityLeft225"⟩ := rfl
theorem quote_decl_14 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight226") =
    some ⟨"$equalityRight226",(.int .w64 .unsigned .size),"$equalityRight226"⟩ := rfl
theorem quote_decl_15 : LaserFragment.fn_934.locals.find? (·.name == "$index227") =
    some ⟨"$index227",(.int .w64 .unsigned .size),"$index227"⟩ := rfl
theorem quote_decl_16 : LaserFragment.fn_934.locals.find? (·.name == "$loadField228") =
    some ⟨"$loadField228",(.int .w8 .unsigned .machine),"$loadField228"⟩ := rfl
theorem quote_decl_17 : LaserFragment.fn_934.locals.find? (·.name == "$initializer229") =
    some ⟨"$initializer229",(.int .w8 .unsigned .machine),"$initializer229"⟩ := rfl
theorem quote_decl_18 : LaserFragment.fn_934.locals.find? (·.name == "escaped@3129") =
    some ⟨"escaped@3129",(.int .w8 .unsigned .machine),"escaped@3129"⟩ := rfl
theorem quote_decl_19 : LaserFragment.fn_934.locals.find? (·.name == "$compoundPlace230") =
    some ⟨"$compoundPlace230",(.int .w64 .unsigned .size),"$compoundPlace230"⟩ := rfl
theorem quote_decl_20 : LaserFragment.fn_934.locals.find? (·.name == "$assignmentRhs231") =
    some ⟨"$assignmentRhs231",(.int .w64 .unsigned .size),"$assignmentRhs231"⟩ := rfl
theorem quote_decl_21 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft232") =
    some ⟨"$equalityLeft232",(.int .w8 .unsigned .machine),"$equalityLeft232"⟩ := rfl
theorem quote_decl_22 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight233") =
    some ⟨"$equalityRight233",(.int .w8 .unsigned .machine),"$equalityRight233"⟩ := rfl
theorem quote_decl_23 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft234") =
    some ⟨"$shortCircuitLeft234",.bool,"$shortCircuitLeft234"⟩ := rfl
theorem quote_decl_24 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult235") =
    some ⟨"$shortCircuitResult235",.bool,"$shortCircuitResult235"⟩ := rfl
theorem quote_decl_25 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft236") =
    some ⟨"$equalityLeft236",(.int .w8 .unsigned .machine),"$equalityLeft236"⟩ := rfl
theorem quote_decl_26 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight237") =
    some ⟨"$equalityRight237",(.int .w8 .unsigned .machine),"$equalityRight237"⟩ := rfl
theorem quote_decl_27 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft238") =
    some ⟨"$shortCircuitLeft238",.bool,"$shortCircuitLeft238"⟩ := rfl
theorem quote_decl_28 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult239") =
    some ⟨"$shortCircuitResult239",.bool,"$shortCircuitResult239"⟩ := rfl
theorem quote_decl_29 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft240") =
    some ⟨"$equalityLeft240",(.int .w8 .unsigned .machine),"$equalityLeft240"⟩ := rfl
theorem quote_decl_30 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight241") =
    some ⟨"$equalityRight241",(.int .w8 .unsigned .machine),"$equalityRight241"⟩ := rfl
theorem quote_decl_31 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft242") =
    some ⟨"$shortCircuitLeft242",.bool,"$shortCircuitLeft242"⟩ := rfl
theorem quote_decl_32 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult243") =
    some ⟨"$shortCircuitResult243",.bool,"$shortCircuitResult243"⟩ := rfl
theorem quote_decl_33 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft244") =
    some ⟨"$equalityLeft244",(.int .w8 .unsigned .machine),"$equalityLeft244"⟩ := rfl
theorem quote_decl_34 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight245") =
    some ⟨"$equalityRight245",(.int .w8 .unsigned .machine),"$equalityRight245"⟩ := rfl
theorem quote_decl_35 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft246") =
    some ⟨"$shortCircuitLeft246",.bool,"$shortCircuitLeft246"⟩ := rfl
theorem quote_decl_36 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult247") =
    some ⟨"$shortCircuitResult247",.bool,"$shortCircuitResult247"⟩ := rfl
theorem quote_decl_37 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft248") =
    some ⟨"$equalityLeft248",(.int .w8 .unsigned .machine),"$equalityLeft248"⟩ := rfl
theorem quote_decl_38 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight249") =
    some ⟨"$equalityRight249",(.int .w8 .unsigned .machine),"$equalityRight249"⟩ := rfl
theorem quote_decl_39 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitLeft250") =
    some ⟨"$shortCircuitLeft250",.bool,"$shortCircuitLeft250"⟩ := rfl
theorem quote_decl_40 : LaserFragment.fn_934.locals.find? (·.name == "$shortCircuitResult251") =
    some ⟨"$shortCircuitResult251",.bool,"$shortCircuitResult251"⟩ := rfl
theorem quote_decl_41 : LaserFragment.fn_934.locals.find? (·.name == "$equalityLeft252") =
    some ⟨"$equalityLeft252",(.int .w8 .unsigned .machine),"$equalityLeft252"⟩ := rfl
theorem quote_decl_42 : LaserFragment.fn_934.locals.find? (·.name == "$equalityRight253") =
    some ⟨"$equalityRight253",(.int .w8 .unsigned .machine),"$equalityRight253"⟩ := rfl

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
