import S4Shape.V2.ScanJoint.StringFailure

-- @ref LLP 0002.003#118-s4-the-route — certify the literal return syntax separately from the still-open pending-task classification.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option backward.isDefEq.respectTransparency false

def literalFour : List Expr → Bool
  | [.lit (.bits .w32 value)] => value == BitVec.ofNat 32 4
  | _ => false

def returnsFour : Stmt → Bool
  | .seq a b => returnsFour a && returnsFour b
  | .ite p _ t f => returnsFour p && returnsFour t && returnsFour f
  | .while p _ _ b => returnsFour p && returnsFour b
  | .ret es => literalFour es
  | _ => true

theorem literal_four_sound (h : literalFour es = true) : es = [.lit (u32 4)] := by
  cases es with
  | nil => contradiction
  | cons first rest =>
    cases rest with
    | cons _ _ =>
      cases first <;> try contradiction
      rename_i value
      cases value <;> try contradiction
      rename_i width bits
      cases width <;> contradiction
    | nil =>
      cases first <;> try contradiction
      rename_i value
      cases value <;> try contradiction
      rename_i width bits
      cases width <;> try contradiction
      change BitVec 32 at bits
      have raw : (bits == BitVec.ofNat 32 4) = true := h
      rw [Hoare.bits_beq] at raw
      have same : bits = BitVec.ofNat 32 4 := BitVec.toNat_inj.mp (of_decide_eq_true raw)
      subst bits
      rfl

inductive ReturnIn : Stmt → List Expr → Prop where
  | here : ReturnIn (.ret es) es
  | seqLeft : ReturnIn a es → ReturnIn (.seq a b) es
  | seqRight : ReturnIn b es → ReturnIn (.seq a b) es
  | itePrep : ReturnIn p es → ReturnIn (.ite p condition yes no) es
  | iteYes : ReturnIn yes es → ReturnIn (.ite p condition yes no) es
  | iteNo : ReturnIn no es → ReturnIn (.ite p condition yes no) es
  | whilePrep : ReturnIn p es → ReturnIn (.while p condition ann body) es
  | whileBody : ReturnIn body es → ReturnIn (.while p condition ann body) es

private theorem and_left (h : (a && b) = true) : a = true := by
  cases a <;> cases b <;> first | rfl | contradiction
private theorem and_right (h : (a && b) = true) : b = true := by
  cases a <;> cases b <;> first | rfl | contradiction

theorem returns_four_sound (site : ReturnIn code es) (checked : returnsFour code = true) : es = [.lit (u32 4)] := by
  induction site with
  | here => exact literal_four_sound checked
  | seqLeft _ ih => exact ih (and_left checked)
  | seqRight _ ih => exact ih (and_right checked)
  | itePrep _ ih => exact ih (and_left (and_left checked))
  | iteYes _ ih => exact ih (and_right (and_left checked))
  | iteNo _ ih => exact ih (and_right checked)
  | whilePrep _ ih => exact ih (and_left checked)
  | whileBody _ ih => exact ih (and_right checked)

def bodyFor (variant : Bool) : Stmt := match loop variant with
  | .while _ _ _ b => b
  | _ => .skip

theorem frozen_body_shape : bodyFor false = ScanSplit.Quoted.quoteBody := rfl
theorem variant_body_shape : bodyFor true = body := rfl

/-- A check of the finite statement tree, not execution or normalization of
the function. The open sites row must still connect this tree to the given
returned Segment's pending task. -/
theorem body_returns_literal_four (variant : Bool) : returnsFour (bodyFor variant) = true := by
  cases variant <;> rfl

theorem body_return_literal (variant : Bool) (site : ReturnIn (bodyFor variant) es) : es = [.lit (u32 4)] :=
  returns_four_sound site (body_returns_literal_four variant)

#print axioms body_returns_literal_four
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
