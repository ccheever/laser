import JsonSpec.Spec

/-! [observed] The reviewed fuel parameter adds no document limit.
-- @ref LLP 0002.003.002#3-decisions — J4: total grammar without fuel exhaustion.
-/
namespace JsonSpec

/-- [inferred] A reader may leave bytes untouched, but cannot invent source bytes. -/
def Nonexpanding (r : Reader α) : Prop :=
  ∀ c x c', r c = some (x, c') → c'.rest.length ≤ c.rest.length

theorem skipSpace_length (bs : Bytes) (i : Nat) :
    (skipSpace bs i).rest.length ≤ bs.length := by
  induction bs generalizing i with
  | nil => simp [skipSpace]
  | cons b bs ih =>
    simp only [skipSpace]
    split
    · exact Nat.le_trans (ih _) (by simp)
    · simp

theorem ws_length (c : Cursor) : (ws c).rest.length ≤ c.rest.length :=
  skipSpace_length c.rest c.offset

theorem byte_length (b : UInt8) : Nonexpanding (byte b) := by
  intro c x c' h
  cases c with | mk rest i =>
    cases rest with
    | nil => simp [byte] at h
    | cons a rest =>
      simp only [byte] at h
      split at h
      · cases h; simp
      · simp at h

theorem literal_length (bs : Bytes) : Nonexpanding (literal bs) := by
  induction bs with
  | nil => intro c x c' h; simp [literal] at h; cases h; exact Nat.le_refl _
  | cons b bs ih =>
    intro c x c' h
    simp only [literal] at h
    cases hb : byte b c with
    | none => simp [hb] at h
    | some pair =>
      obtain ⟨u, mid⟩ := pair
      simp [hb] at h
      exact Nat.le_trans (ih mid x c' h) (byte_length b c u mid hb)

theorem scanDigits_length (bs : Bytes) (i : Nat) (acc : Bytes) :
    (scanDigits bs i acc).2.rest.length ≤ bs.length := by
  induction bs generalizing i acc with
  | nil => simp [scanDigits]
  | cons b bs ih =>
    simp only [scanDigits]
    split
    · exact Nat.le_trans (ih _ _) (by simp)
    · simp

/-- [observed] Arbitrary larger fuels give identical results, including refusals.
Even a zero-byte item is safe: a recursive step must consume its comma. -/
theorem separated_fuel_eq (item : Reader Tape) (hi : Nonexpanding item)
    (close : UInt8) (c : Cursor) (acc : Tape) (empty : Bool)
    (f g : Nat) (hf : c.rest.length + 1 ≤ f) (hg : c.rest.length + 1 ≤ g) :
    separated item close f empty c acc = separated item close g empty c acc := by
  induction f generalizing g c acc empty with
  | zero => omega
  | succ f ih =>
    cases g with
    | zero => omega
    | succ g =>
      simp only [separated]
      split
      · rfl
      · cases he : item (ws c) with
        | none => simp
        | some pair =>
          obtain ⟨events, mid⟩ := pair
          simp only [Bind.bind, Option.bind]
          split
          · rfl
          · cases hb : byte 44 (ws mid) with
            | none => simp
            | some pair =>
              obtain ⟨u, next⟩ := pair
              have hm := hi (ws c) events mid he
              have hw := ws_length c
              have hw' := ws_length mid
              have hc : next.rest.length < (ws mid).rest.length := by
                cases hwc : (ws mid).rest with
                | nil => simp [byte, hwc] at hb
                | cons a bs =>
                  simp only [byte, hwc] at hb
                  split at hb
                  · cases hb; simp
                  · simp at hb
              exact ih next (events.reverse ++ acc) false g (by omega) (by omega)

theorem stringBody_length (bs : Bytes) (i : Nat) (acc : Bytes)
    (s : Bytes) (c : Cursor) (h : stringBody bs i acc = some (s, c)) :
    c.rest.length ≤ bs.length := by
  unfold stringBody at h
  split at h
  all_goals
    repeat' first
      | simp only [Bind.bind, Option.bind] at h
      | dsimp only at h
      | split at h
  all_goals first
    | contradiction
    | (cases h; simp)
    | exact Nat.le_trans (stringBody_length _ _ _ _ _ h) (by simp only [List.length_cons]; omega)
termination_by bs.length

theorem string_length : Nonexpanding string := by
  intro c s c' h
  simp only [string] at h
  cases hb : byte 34 c with
  | none => simp [hb] at h
  | some pair =>
    obtain ⟨u, mid⟩ := pair
    simp [hb] at h
    exact Nat.le_trans (stringBody_length _ _ _ _ _ h) (byte_length 34 c u mid hb)

theorem byte_pair_length (b : UInt8) (c : Cursor) (p : Unit × Cursor)
    (h : byte b c = some p) : p.2.rest.length ≤ c.rest.length :=
  byte_length b c p.1 p.2 (by simpa using h)

theorem digits_length (c : Cursor) : (digits c).2.rest.length ≤ c.rest.length :=
  scanDigits_length c.rest c.offset []

/-- [observed] Retaining the elaborated continuations keeps the number proof
from multiplying all sign, fraction, exponent and range branches together. -/
theorem number_length : Nonexpanding number := by
  intro c x c' h
  delta number at h
  extract_lets negative kWhole kSign at h
  have hw : ∀ (p : Bytes × Cursor) e out, kWhole p = some (e, out) →
      out.rest.length ≤ p.2.rest.length := by
    intro ⟨whole, cur⟩ e out hp
    dsimp (config := {zeta := false}) only [kWhole] at hp
    extract_lets hasDot kFraction at hp
    have hf : ∀ (p : Bytes × Cursor) e out, kFraction p = some (e, out) →
        out.rest.length ≤ p.2.rest.length := by
      intro ⟨fraction, cur⟩ e out hp
      dsimp (config := {zeta := false}) only [kFraction] at hp
      extract_lets hasExp kExponent kExpSign at hp
      have he : ∀ (p : Int × Cursor) e out, kExponent p = some (e, out) →
          out.rest.length ≤ p.2.rest.length := by
        intro ⟨exponent, cur⟩ e out hp
        dsimp only [kExponent] at hp
        repeat' first
          | simp only [Bind.bind, Option.bind, Pure.pure] at hp
          | dsimp only at hp
          | split at hp
        all_goals simp_all
      clear_value kExponent
      dsimp only [kExpSign] at hp
      repeat' first
        | simp only [Bind.bind, Option.bind, Option.map] at hp
        | dsimp only at hp
        | split at hp
      all_goals first
        | contradiction
        | grind only [→ byte_pair_length, digits_length]
    clear_value kFraction
    repeat' first
      | simp only [Bind.bind, Option.bind] at hp
      | dsimp only at hp
      | split at hp
    all_goals first
      | contradiction
      | grind only [→ byte_pair_length, digits_length]
  clear_value kWhole
  dsimp only [kSign] at h
  repeat' first
    | simp only [Bind.bind, Option.bind, Option.map, Pure.pure] at h
    | dsimp only at h
    | split at h
  all_goals first
    | contradiction
    | grind only [→ byte_pair_length, digits_length]

theorem separated_length (item : Reader Tape) (hi : Nonexpanding item)
    (fuel : Nat) (closer : UInt8) (empty : Bool) (acc : Tape) :
    Nonexpanding (fun c => separated item closer fuel empty c acc) := by
  induction fuel generalizing empty acc with
  | zero => intro c ts out h; simp [separated] at h
  | succ fuel ih =>
    intro c ts out h
    have hit : ∀ cur p, item cur = some p → p.2.rest.length ≤ cur.rest.length := by
      intro cur p hp
      exact hi cur p.1 p.2 (by simpa using hp)
    have hrec : ∀ emp acc cur p, separated item closer fuel emp cur acc = some p →
        p.2.rest.length ≤ cur.rest.length := by
      intro emp acc cur p hp
      exact ih emp acc cur p.1 p.2 (by simpa using hp)
    simp only [separated] at h
    repeat' first
      | simp only [Bind.bind, Option.bind, Pure.pure] at h
      | dsimp only at h
      | split at h
    all_goals first
      | contradiction
      | grind only [→ byte_pair_length, ws_length]

theorem member_length (r : Reader Tape) (hr : Nonexpanding r) :
    Nonexpanding (fun c => do
      let (key, c) ← string c
      let (_, c) ← byte 58 (ws c)
      let (ts, c) ← r c
      return (.string key :: ts, c)) := by
  intro c ts out h
  have hs : ∀ cur p, string cur = some p → p.2.rest.length ≤ cur.rest.length := by
    intro cur p hp
    exact string_length cur p.1 p.2 (by simpa using hp)
  have hv : ∀ cur p, r cur = some p → p.2.rest.length ≤ cur.rest.length := by
    intro cur p hp
    exact hr cur p.1 p.2 (by simpa using hp)
  repeat' first
    | simp only [Bind.bind, Option.bind, Pure.pure] at h
    | dsimp only at h
    | split at h
  all_goals first
    | contradiction
    | grind only [→ byte_pair_length, ws_length]

theorem value_length (n d : Nat) : Nonexpanding (value n d) := by
  have hs : ∀ cur p, string cur = some p → p.2.rest.length ≤ cur.rest.length := by
    intro cur p hp
    exact string_length cur p.1 p.2 (by simpa using hp)
  have hn : ∀ cur p, number cur = some p → p.2.rest.length ≤ cur.rest.length := by
    intro cur p hp
    exact number_length cur p.1 p.2 (by simpa using hp)
  have hl : ∀ bs cur p, literal bs cur = some p → p.2.rest.length ≤ cur.rest.length := by
    intro bs cur p hp
    exact literal_length bs cur p.1 p.2 (by simpa using hp)
  induction d with
  | zero =>
    intro c ts out h
    rw [value] at h
    repeat' first
      | simp only [Bind.bind, Option.bind, Pure.pure] at h
      | dsimp only at h
      | split at h
    all_goals first
      | contradiction
      | grind only [ws_length]
  | succ d ih =>
    intro c ts out h
    have ha : ∀ cur p, separated (value n d) 93 (n + 1) true cur [] = some p →
        p.2.rest.length ≤ cur.rest.length := by
      intro cur p hp
      exact separated_length _ ih _ _ _ _ cur p.1 p.2 (by simpa using hp)
    let member : Reader Tape := fun c => do
      let (key, c) ← string c
      let (_, c) ← byte 58 (ws c)
      let (ts, c) ← value n d c
      return (.string key :: ts, c)
    have hm : Nonexpanding member := member_length _ ih
    have ho : ∀ cur p, separated member 125 (n + 1) true cur [] = some p →
        p.2.rest.length ≤ cur.rest.length := by
      intro cur p hp
      exact separated_length _ hm _ _ _ _ cur p.1 p.2 (by simpa using hp)
    rw [value] at h
    change (do
      let c := ws c
      match c.rest.head? with
      | some 34 => do let (s, c) ← string c; pure ([.string s], c)
      | some 116 => do let (_, c) ← literal [116, 114, 117, 101] c; pure ([.trueValue], c)
      | some 102 => do let (_, c) ← literal [102, 97, 108, 115, 101] c; pure ([.falseValue], c)
      | some 110 => do let (_, c) ← literal [110, 117, 108, 108] c; pure ([.nullValue], c)
      | some 91 => do
        let (_, c) ← byte 91 c
        let (ts, c) ← separated (value n d) 93 (n + 1) true c []
        pure (.arrayOpen :: ts ++ [.arrayClose], c)
      | some 123 => do
        let (_, c) ← byte 123 c
        let (ts, c) ← separated member 125 (n + 1) true c []
        pure (.objectOpen :: ts ++ [.objectClose], c)
      | _ => do let (x, c) ← number c; pure ([x], c)) = some (ts, out) at h
    clear_value member
    repeat' first
      | simp only [Bind.bind, Option.bind, Pure.pure] at h
      | dsimp only at h
      | split at h
    all_goals first
      | contradiction
      | grind only [→ byte_pair_length, ws_length]

/-- [observed] At an array call, the reviewed `sourceBytes + 1` is adequate
whenever the cursor is within that source. Both success and refusal are stable. -/
theorem array_fuel_adequate (n d : Nat) (c : Cursor) (acc : Tape) (empty : Bool)
    (fuel : Nat) (hc : c.rest.length ≤ n) (hf : c.rest.length + 1 ≤ fuel) :
    separated (value n d) 93 (n + 1) empty c acc =
      separated (value n d) 93 fuel empty c acc :=
  separated_fuel_eq _ (value_length n d) _ c acc empty _ _ (by omega) hf

/-- [observed] The same bound covers object keys, colons and values together. -/
theorem object_fuel_adequate (n d : Nat) (c : Cursor) (acc : Tape) (empty : Bool)
    (fuel : Nat) (hc : c.rest.length ≤ n) (hf : c.rest.length + 1 ≤ fuel) :
    let member : Reader Tape := fun c => do
      let (key, c) ← string c
      let (_, c) ← byte 58 (ws c)
      let (ts, c) ← value n d c
      return (.string key :: ts, c)
    separated member 125 (n + 1) empty c acc =
      separated member 125 fuel empty c acc := by
  exact separated_fuel_eq _ (member_length _ (value_length n d)) _ c acc empty _ _
    (by omega) hf

#print axioms array_fuel_adequate
#print axioms object_fuel_adequate
#print axioms value_length
#print axioms separated_length
#print axioms member_length
#print axioms stringBody_length
#print axioms string_length
#print axioms byte_pair_length
#print axioms digits_length
#print axioms number_length
#print axioms skipSpace_length
#print axioms ws_length
#print axioms byte_length
#print axioms literal_length
#print axioms scanDigits_length
#print axioms separated_fuel_eq

end JsonSpec
