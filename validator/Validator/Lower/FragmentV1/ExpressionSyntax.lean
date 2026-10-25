import Validator.Lower.FragmentV1.RecipeSyntax

/-!
[inferred] Relate the recursive arithmetic simulation to the independently
checked recipe generator, including exact temporary depths and register reads.
-- @ref LLP 0002.003#34-producers — the recursive proof applies to certificate syntax.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Expression
open Recipe
set_option backward.isDefEq.respectTransparency false

@[local simp] theorem binop_beq_syntax (a b : BinOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

@[local simp] theorem unop_beq_syntax (a b : UnOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

@[local simp] theorem reg_zero_syntax : reg 0 = 0 := rfl
@[local simp] theorem reg_one_syntax : reg 1 = 1 := rfl

def Tree.Allocated (ctx : Certificate.Context) : Tree width → Prop
  | .literal _ => True
  | .local name r _ _ _ => ∃ home, Certificate.contextHome ctx name = .ok home ∧
      home.indirect = false ∧ home.register = some r ∧
      ∃ sign kind, home.ty = .int width sign kind
  | .neg arg | .not arg => arg.Allocated ctx
  | .binary _ lhs rhs => lhs.Allocated ctx ∧ rhs.Allocated ctx

theorem Tree.expressionType (tree : Tree width) (ctx : Certificate.Context)
    (h : tree.Allocated ctx) :
    ∃ sign kind, Certificate.expressionType ctx tree.source = .ok (.int width sign kind) := by
  induction tree with
  | literal v => exact ⟨.unsigned, .machine, rfl⟩
  | «local» name r value h0 h1 =>
    obtain ⟨home, hl, _, _, sign, kind, hty⟩ := h
    exact ⟨sign, kind, by simp [Tree.source, Certificate.expressionType, hl, hty,
      pure, bind, Except.bind, Except.pure]⟩
  | neg arg ih =>
    obtain ⟨sign, kind, ht⟩ := ih h
    exact ⟨.unsigned, .machine, by simp [Tree.source, Certificate.expressionType, ht,
      pure, bind, Except.bind, Except.pure]⟩
  | not arg ih =>
    obtain ⟨sign, kind, ht⟩ := ih h
    exact ⟨.unsigned, .machine, by simp [Tree.source, Certificate.expressionType, ht,
      pure, bind, Except.bind, Except.pure]⟩
  | binary op lhs rhs il ir =>
    obtain ⟨sign, kind, ht⟩ := il h.1
    cases op <;> exact ⟨.unsigned, .machine, by
      simp [Tree.source, Op.ir, Certificate.expressionType, ht,
        pure, bind, Except.bind, Except.pure]⟩

def slots (ctx : Certificate.Context) (depth : Nat) : Nat :=
  ctx.frame.offset+ctx.frame.temporaries[depth]!

def DirectTemps (ctx : Certificate.Context) : Prop :=
  ∀ d, d < 64 → slots ctx d % 8 = 0 ∧ slots ctx d / 8 < 4096

/-- No execution assumption: the builder's complete straight-line output is
exactly the list used by Tree.correct. -/
theorem Tree.recipe (tree : Tree width) (ctx : Certificate.Context) (depth : Nat)
    (h : tree.Allocated ctx) (hf : depth+tree.height < 64) (ht : DirectTemps ctx) :
    ActionCode (Certificate.expression ctx depth tree.source) (tree.code (slots ctx) depth) := by
  induction tree generalizing depth with
  | literal value =>
    have hd : ¬depth ≥ 64 := by simp [Tree.height] at hf; omega
    simpa only [Tree.source, Certificate.expression, hd, ite_false, Tree.code, reg_zero_syntax]
      using action_constant 0 (value.setWidth 64)
  | «local» name r value h0 h1 =>
    obtain ⟨home, hl, hind, hreg, sign, kind, hty⟩ := h
    have hd : ¬depth ≥ 64 := by simp [Tree.height] at hf; omega
    have he : Certificate.expression ctx depth (.local name) = Certificate.move 0 (reg r) := by
      rw [Certificate.expression]
      simp only [hd, ite_false]
      rw [hl]
      change Certificate.readHome ctx.frame home 0 = Certificate.move 0 (reg r)
      simp only [Certificate.readHome, hind, Bool.false_eq_true, ite_false, hreg]
      rfl
    rw [Tree.source, he]
    exact action_move 0 r
  | neg arg ih =>
    have hd : ¬depth ≥ 64 := by simp [Tree.height] at hf; omega
    have harg := ih (depth+1) h (by simp [Tree.height] at hf; omega)
    obtain ⟨sign, kind, htype⟩ := arg.expressionType ctx h
    have ha : Certificate.expression ctx depth (Expr.unary .neg .unsigned arg.source) =
        (do Certificate.expression ctx (depth+1) arg.source
            Certificate.ins (negate 0)
            Certificate.normalize 0 (.int width sign kind)) := by
      rw [Certificate.expression]
      simp only [hd, ite_false]
      rw [htype]
      rfl
    rw [Tree.source, ha]
    have hc := action_sequence _ _ _ _ harg
      (action_sequence _ _ _ _ (action_instruction (negate 0)) (action_normalize width 0 sign kind))
    simpa [Tree.code, List.append_assoc] using hc
  | not arg ih =>
    have hd : ¬depth ≥ 64 := by simp [Tree.height] at hf; omega
    have harg := ih (depth+1) h (by simp [Tree.height] at hf; omega)
    obtain ⟨sign, kind, htype⟩ := arg.expressionType ctx h
    have ha : Certificate.expression ctx depth (Expr.unary .not .unsigned arg.source) =
        (do Certificate.expression ctx (depth+1) arg.source
            Certificate.ins (complement 0)
            Certificate.normalize 0 (.int width sign kind)) := by
      rw [Certificate.expression]
      simp only [hd, ite_false]
      rw [htype]
      rfl
    rw [Tree.source, ha]
    have hc := action_sequence _ _ _ _ harg
      (action_sequence _ _ _ _ (action_instruction (complement 0)) (action_normalize width 0 sign kind))
    simpa [Tree.code, List.append_assoc] using hc
  | binary op lhs rhs il ir =>
    have hd : ¬depth ≥ 64 := by simp [Tree.height] at hf; omega
    have hd' : depth < 64 := by omega
    have hl : depth+1+lhs.height < 64 := by simp [Tree.height] at hf; omega
    have hr : depth+1+rhs.height < 64 := by simp [Tree.height] at hf; omega
    have al := il (depth+1) h.1 hl
    have ar := ir (depth+1) h.2 hr
    obtain ⟨sign, kind, htype⟩ := lhs.expressionType ctx h.1
    have ast := action_slot_direct false 0 ctx.frame (ctx.frame.temporaries[depth]!) (ht depth hd')
    have ald := action_slot_direct true 0 ctx.frame (ctx.frame.temporaries[depth]!) (ht depth hd')
    have hst : ActionCode (Certificate.slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)) [save (slots ctx) depth] := ast
    have hld : ActionCode (Certificate.slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)) [restore (slots ctx) depth] := ald
    have ha : Certificate.expression ctx depth (Expr.binary op.ir .unsigned lhs.source rhs.source) =
        (do Certificate.expression ctx (depth+1) lhs.source
            Certificate.slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
            Certificate.expression ctx (depth+1) rhs.source
            Certificate.move 1 0
            Certificate.slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
            Certificate.ins op.instruction
            Certificate.normalize 0 (.int width sign kind)) := by
      cases op <;> rw [Op.ir, Certificate.expression] <;>
        simp only [hd, ite_false, binop_beq_syntax, Bool.false_or, decide_false,
          Bool.false_eq_true] <;> rw [htype] <;> rfl
    rw [Tree.source, ha]
    have hb := action_sequence _ _ _ _ al (action_sequence _ _ _ _ hst
      (action_sequence _ _ _ _ ar (action_sequence _ _ _ _ (action_move 1 0)
        (action_sequence _ _ _ _ hld (action_sequence _ _ _ _ (action_instruction op.instruction)
          (action_normalize width 0 sign kind))))))
    simpa [Tree.code, List.append_assoc] using hb

#print axioms Tree.expressionType
#print axioms Tree.recipe
end Expression
end Validator.Lower.FragmentV1
