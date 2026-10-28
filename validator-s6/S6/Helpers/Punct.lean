import S6.Helpers.Tables
import Validator.Showcase.LexerLeaf.Simple.Punct

-- @ref LLP 0002.003.001#8-the-s6-pilot — punctuation's actual short circuits and early returns.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

/-- Source decision trees can return early without consuming any caller frame. -/
theorem early_nat_branch {condition : Prop} [Decidable condition] (test : ExprPath ls p expr scope (.bool (decide condition)) scope)
    (bound : literal ≤ kind.max)
    (positive : condition → result = literal)
    (negative : ¬condition → BodyPath ls p rest scope (.returned (Val.nat kind result)) scope) :
    BodyPath ls p (.branch expr [.earlyReturn (.num kind literal)] [] :: rest) scope
      (.returned (Val.nat kind result)) scope := by
  apply BodyPath.branch test
  by_cases yes : condition
  · simp only [yes,decide_true,↓reduceIte]
    rw [positive yes]
    exact BodyPath.earlyReturn (ExprPath.num bound)
  · simpa only [yes,decide_false,Bool.false_eq_true,↓reduceIte,List.nil_append] using negative yes

def singlePunct (c : Nat) : Nat :=
  match c with
  | 40 => 23 | 41 => 24 | 123 => 25 | 125 => 26 | 91 => 27 | 93 => 28
  | 44 => 29 | 58 => 30 | 63 => 31 | 46 => 32 | 61 => 33 | 43 => 34
  | 45 => 35 | 42 => 36 | 47 => 37 | 37 => 38 | 60 => 39 | 62 => 40 | 33 => 41
  | _ => 0

def punctArms : List (Option Nat × Surface.Expr) := [
  (some 40,.num .u32 23),(some 41,.num .u32 24),(some 123,.num .u32 25),
  (some 125,.num .u32 26),(some 91,.num .u32 27),(some 93,.num .u32 28),
  (some 44,.num .u32 29),(some 58,.num .u32 30),(some 63,.num .u32 31),
  (some 46,.num .u32 32),(some 61,.num .u32 33),(some 43,.num .u32 34),
  (some 45,.num .u32 35),(some 42,.num .u32 36),(some 47,.num .u32 37),
  (some 37,.num .u32 38),(some 60,.num .u32 39),(some 62,.num .u32 40),
  (some 33,.num .u32 41),(none,.num .u32 0)]

theorem punct_lookup (c : Nat) : ∃ tag,
    punctArms.find? (fun arm => arm.1.isNone || arm.1 == some c) = some (tag,.num .u32 (singlePunct c)) ∧
    singlePunct c ≤ IntTy.u32.max := by
  by_cases known : c ∈ [40,41,123,125,91,93,44,58,63,46,61,43,45,42,47,37,60,62,33]
  · simp only [List.mem_cons,List.mem_nil_iff,or_false] at known
    rcases known with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      exact ⟨_,rfl,by decide⟩
  · simp only [List.mem_cons,List.mem_nil_iff,or_false,not_or] at known
    rcases known with ⟨h40,h41,h123,h125,h91,h93,h44,h58,h63,h46,h61,h43,h45,h42,h47,h37,h60,h62,h33⟩
    have all : ∀ n ∈ [40,41,123,125,91,93,44,58,63,46,61,43,45,42,47,37,60,62,33], (n == c) = false := by
      intro n member
      simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
        simp_all [beq_eq_false_iff_ne,Ne.symm]
    refine ⟨none,?_,?_⟩
    · simp only [punctArms,List.find?,Option.isNone_some,Bool.false_or,Option.isNone_none,Bool.true_or]
      simp_all [singlePunct,Bool.beq_eq_decide_eq]
    · simp_all [singlePunct,IntTy.max]

theorem punct_source_path (scope : Scope) (c next : BitVec 8)
    (readC : machineRead scope.context scope.loans "c" = .ok (Val.nat .u8 c.toNat))
    (readNext : machineRead scope.context scope.loans "next" = .ok (Val.nat .u8 next.toNat)) :
    BodyPath fullLayouts fullProgram punct.body scope
      (.returned (Val.nat .u32 (punctCode c.toNat next.toNat))) scope := by
  have ceq (n : Nat) (small : n < 256) : ExprPath fullLayouts fullProgram
      (.binary .eq (.var "c") (.num .u8 n)) scope (.bool (c.toNat == n)) scope :=
    ExprPath.nat_binary (ExprPath.var readC) (ExprPath.num (by change n ≤ 255; omega)) rfl rfl c.isLt small rfl
  have neq (n : Nat) (small : n < 256) : ExprPath fullLayouts fullProgram
      (.binary .eq (.var "next") (.num .u8 n)) scope (.bool (next.toNat == n)) scope :=
    ExprPath.nat_binary (ExprPath.var readNext) (ExprPath.num (by change n ≤ 255; omega)) rfl rfl next.isLt small rfl
  have tail (initial : ¬ (next.toNat = 61 ∧ (c.toNat = 61 ∨ c.toNat = 33 ∨ c.toNat = 60 ∨ c.toNat = 62))) :
      BodyPath fullLayouts fullProgram (punct.body.drop 1) scope
        (.returned (Val.nat .u32 (punctCode c.toNat next.toNat))) scope := by
    apply early_nat_branch (condition := c.toNat = 38 ∧ next.toNat = 38)
      (by simpa only [Bool.decide_and,Bool.beq_eq_decide_eq] using ExprPath.andThen (ceq 38 (by decide)) (neq 38 (by decide))) (by decide)
    · intro yes; rcases yes with ⟨hc,hn⟩; simp [punctCode,hc,hn]
    intro no20
    apply early_nat_branch (condition := c.toNat = 124 ∧ next.toNat = 124)
      (by simpa only [Bool.decide_and,Bool.beq_eq_decide_eq] using ExprPath.andThen (ceq 124 (by decide)) (neq 124 (by decide))) (by decide)
    · intro yes; rcases yes with ⟨hc,hn⟩; simp [punctCode,hc,hn]
    intro no21
    apply early_nat_branch (condition := c.toNat = 61 ∧ next.toNat = 62)
      (by simpa only [Bool.decide_and,Bool.beq_eq_decide_eq] using ExprPath.andThen (ceq 61 (by decide)) (neq 62 (by decide))) (by decide)
    · intro yes; rcases yes with ⟨hc,hn⟩; simp [punctCode,hc,hn]
    intro no22
    have code : punctCode c.toNat next.toNat = singlePunct c.toNat := by
      have no16 : ¬ (next.toNat = 61 ∧ c.toNat = 61) := by omega
      have no17 : ¬ (next.toNat = 61 ∧ c.toNat = 33) := by omega
      have no18 : ¬ (next.toNat = 61 ∧ c.toNat = 60) := by omega
      have no19 : ¬ (next.toNat = 61 ∧ c.toNat = 62) := by omega
      simp only [punctCode,no16,no17,no18,no19,no20,no21,no22,ite_false,singlePunct]
      (repeat' split) <;> simp_all [singlePunct,Bool.beq_eq_decide_eq]
    rw [code]
    obtain ⟨tag,lookup,bound⟩ := punct_lookup c.toNat
    exact BodyPath.result (match_nat_path (ExprPath.var readC) (nat_value .u8 c.toNat c.isLt)
      lookup (ExprPath.num bound))
  change BodyPath fullLayouts fullProgram (.branch _ _ _ :: _) _ _ _
  apply BodyPath.branch (neq 61 (by decide))
  by_cases hn : next.toNat = 61
  · simp only [hn,beq_self_eq_true,↓reduceIte,List.nil_append,List.cons_append]
    apply early_nat_branch (ceq 61 (by decide)) (by decide)
    · intro hc; simp [punctCode,hn,hc]
    intro no16
    apply early_nat_branch (ceq 33 (by decide)) (by decide)
    · intro hc; simp [punctCode,hn,hc]
    intro no17
    apply early_nat_branch (ceq 60 (by decide)) (by decide)
    · intro hc; simp [punctCode,hn,hc]
    intro no18
    apply early_nat_branch (ceq 62 (by decide)) (by decide)
    · intro hc; simp [punctCode,hn,hc]
    intro no19
    simpa only [punct,List.drop_succ_cons,List.drop_zero,hn] using tail (by omega)
  · simpa only [punct,List.drop_succ_cons,List.drop_zero,hn,beq_iff_eq,decide_false,Bool.false_eq_true,↓reduceIte,List.nil_append] using (show BodyPath fullLayouts fullProgram _ _ _ _ from tail (by omega))

theorem punct_normal : Joint.Normal LaserFragment.fn_951 punct Joint.Entry.punct := by
  intro a c entry ready contract
  obtain ⟨byte,next,inputs,read,readNext,mem,initialized⟩ := contract
  obtain ⟨exit_,values,t,count,segment,post,safe,immutable⟩ :=
    Simple.punct a c byte next LaserFragment.fn_951 rfl c ⟨ready.1,⟨rfl,ready⟩,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  obtain ⟨rfl,_,_,effect,_⟩ := post
  refine ⟨[u32 (punctCode byte.toNat next.toNat)],t,Val.nat .u32 (punctCode byte.toNat next.toNat),entry,
    ⟨count,segment,safe,immutable⟩,effect.1,effect.2.1,punct_source_path entry byte next read readNext,?_,rfl,?_,?_,?_⟩
  · simp [punct]
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans mem
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans initialized
  · simp [InoutsAgree,LaserFragment.fn_951]

#print axioms early_nat_branch
#print axioms punct_lookup
#print axioms punct_source_path
#print axioms punct_normal
end S6.Pilot
