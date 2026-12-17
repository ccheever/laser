-- @ref LLP 0049.012.007#revision — only the two arm results survive.
-- Their types prevent a rewrite when the raw word escapes.
private theorem zero_left (x : Word) : (0 : Word) = x ↔ x = 0 := eq_comm

private theorem byteTotal_zero (x : Word) :
    byteTotal x 8 = 0 ↔ x = 0#64 := by
  have lanes (n : Nat) (h : byteTotal x n = 0) : ∀ i < n, lane x i = 0#8 := by
    induction n with
    | zero => intro i hi; omega
    | succ n ih =>
      rw [byteTotal, Nat.add_eq_zero_iff] at h
      intro i hi
      by_cases e : i = n
      · subst i; exact BitVec.eq_of_toNat_eq h.2
      · exact ih h.1 i (by omega)
  constructor
  · intro h
    apply by_lane
    intro i hi
    rw [lanes 8 h i hi]
    simp [lane]
  · intro h; subst x; rfl

private theorem total_zero (n : Nat) (lt : n < 2^64) :
    BitVec.ofNat 64 n = 0#64 ↔ n = 0 := by
  constructor
  · intro e
    have h := congrArg BitVec.toNat e
    simpa only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt lt, BitVec.toNat_zero] using h
  · intro e; subst n; rfl

private def sameZero : Option (List Value) → Option (List Value) → Prop
  | some [a], some [b] => ∀ w : Nat → Word, eval w a = 0#64 ↔ eval w b = 0#64
  | _, _ => False

open Lean Elab Tactic in
elab "decode_zero" : tactic => liftMetaTactic1 fun g => do
  let goal ← g.getType
  unless goal.isAppOf ``sameZero do throwError "expected zero observation"
  let a ← Meta.reduce goal.appFn!.appArg!
  let b ← Meta.reduce goal.appArg!
  unless a.isAppOf ``Option.some && b.isAppOf ``Option.some do
    throwError "invalid portable packet"
  g.replaceTargetDefEq (mkApp2 (mkConst ``sameZero) a b)

private def branch {α : Type} (xs : Option (List Word)) (yes no : Option α) : Option α :=
  (xs.bind fun | [r] => some r | _ => none).bind fun r => if r = 0#64 then yes else no

private theorem sameBranch (a b : Block)
    (layout : a.program.layout = b.program.layout)
    (eq : sameZero (portable a.program) (portable b.program)) (args : List Input)
    {α : Type} (yes no : Option α) : branch (k a args) yes no = branch (k b args) yes no := by
  unfold k applyBlock
  rw [layout]
  cases ha : portable a.program <;> cases hb : portable b.program <;>
    simp only [ha, hb, sameZero] at eq <;> try contradiction
  rename_i as' bs'
  rcases as' with _|⟨x,_|xs⟩ <;> try contradiction
  rcases bs' with _|⟨y,_|ys⟩ <;> try contradiction
  cases marshal b.program.layout args <;> simp [branch, eq]
