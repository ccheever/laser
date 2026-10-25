import Validator.Showcase.LexerCore.ScanIdentPunct.Route

/-!
[inferred] The disjoint selector skips decimal, quote, template and color arms
by their actual inlined tests. None of those arms' split theorems is assumed.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exclusive punctuation routing.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem digit_false_exec (byte : BitVec 8) (digit : digitByte byte.toNat = false) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("c@1484",.bits .w8 byte)]
      digitPrep = .ok (env,none) ∧ Symbolic.eval env Symbolic.noLengths (.local "$shortCircuitResult78") = .ok (.bool false) := by
  by_cases lower : 48 ≤ byte.toNat <;> by_cases upper : byte.toNat ≤ 57
  all_goals simp [digitByte,lower,upper] at digit
  all_goals simp [digitPrep_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,
    u8,Ty.accepts,Value.asBool,unsigned_ge,unsigned_le,Width.bits,BitVec.toNat_ofNat,lower,upper,
    BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem quote_false_exec (byte : BitVec 8) (ne : byte.toNat ≠ 34) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("c@1484",.bits .w8 byte)]
      quotePrep = .ok (env,none) ∧ Symbolic.eval env Symbolic.noLengths
        (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209"))) = .ok (.bool false) := by
  have neq : byte ≠ (34#8) := by intro eq; subst byte; exact ne rfl
  simp [quotePrep_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,u8,Ty.accepts,
    Value.asBool,unsigned_eq,Width.bits,BEq.beq,instBEqWidth.beq,neq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem template_false_exec (byte : BitVec 8) (ne : byte.toNat ≠ 96) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("c@1484",.bits .w8 byte)]
      templatePrep = .ok (env,none) ∧ Symbolic.eval env Symbolic.noLengths
        (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256"))) = .ok (.bool false) := by
  have neq : byte ≠ (96#8) := by intro eq; subst byte; exact ne rfl
  simp [templatePrep_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,u8,Ty.accepts,
    Value.asBool,unsigned_eq,Width.bits,BEq.beq,instBEqWidth.beq,neq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem color_false_exec (byte : BitVec 8) (ne : byte.toNat ≠ 35) :
    ∃ env, Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("c@1484",.bits .w8 byte)]
      colorPrep = .ok (env,none) ∧ Symbolic.eval env Symbolic.noLengths
        (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272"))) = .ok (.bool false) := by
  have neq : byte ≠ (35#8) := by intro eq; subst byte; exact ne rfl
  simp [colorPrep_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,scanKeep,scanReadonly,u8,Ty.accepts,
    Value.asBool,unsigned_eq,Width.bits,BEq.beq,instBEqWidth.beq,neq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem nonidentifier_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad : Nat) (byte : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad)) (selector : IdentifierPunctuation byte.toNat)
    (todo : c.todo = .stmt nonIdentifier::rest) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad) ∧
      t.todo = .stmt punctuationBody::rest := by
  have input : Inputs c [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact carried ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env,exec,test⟩ := digit_false_exec byte selector.1
  obtain ⟨p,path,pLive,pInv,pCarry,pAgree,pTodo⟩ := route_select a c initial current start finish cursor available bad byte
    digitPrep (.local "$shortCircuitResult78") decimalIgnored afterDigit false rest _ env live inv carried input
    (by simpa only [nonIdentifier_shape] using todo) (by simp [Avoids,extra,digitPrep_shape]) exec test
  have pInput : Inputs p [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact pCarry ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env1,exec1,test1⟩ := quote_false_exec byte selector.2.1
  obtain ⟨q,path1,qLive,qInv,qCarry,qAgree,qTodo⟩ := route_select a p initial current start finish cursor available bad byte
    quotePrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft208") (.local "$equalityRight209")))
    quotedIgnored afterQuote false rest _ env1 pLive pInv pCarry pInput
    (by simpa only [Bool.false_eq_true,ite_false,afterDigit_shape] using pTodo) (by simp [Avoids,extra,quotePrep_shape]) exec1 test1
  have qInput : Inputs q [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact qCarry ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env2,exec2,test2⟩ := template_false_exec byte selector.2.2.1
  obtain ⟨r,path2,rLive,rInv,rCarry,rAgree,rTodo⟩ := route_select a q initial current start finish cursor available bad byte
    templatePrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft255") (.local "$equalityRight256")))
    templateIgnored afterTemplate false rest _ env2 qLive qInv qCarry qInput
    (by simpa only [Bool.false_eq_true,ite_false,afterQuote_shape] using qTodo) (by simp [Avoids,extra,templatePrep_shape]) exec2 test2
  have rInput : Inputs r [("c@1484",.bits .w8 byte)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv; exact rCarry ("c@1484",.bits .w8 byte) (by simp [carry])
  obtain ⟨env3,exec3,test3⟩ := color_false_exec byte selector.2.2.2
  obtain ⟨t,path3,tLive,tInv,tCarry,tAgree,tTodo⟩ := route_select a r initial current start finish cursor available bad byte
    colorPrep (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft271") (.local "$equalityRight272")))
    colorIgnored punctuationBody false rest _ env3 rLive rInv rCarry rInput
    (by simpa only [Bool.false_eq_true,ite_false,afterTemplate_shape] using rTodo) (by simp [Avoids,extra,colorPrep_shape]) exec3 test3
  exact ⟨t,path.trans (path1.trans (path2.trans path3)),tLive,tInv,tCarry,
    by simpa only [Bool.false_eq_true,ite_false] using tTodo⟩

#print axioms nonidentifier_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
