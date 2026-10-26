import S4Shape.V2.Scan.Admission

/-!
[inferred] Residuals are body simulations at synchronized headers,
not duplicate whole-function completion assumptions. They retain the exact
frozen invariant, aliases, byte initialization and write/effect bounds.
-- @ref LLP 0002.003#118-s4-the-route — expose independent token-route simulations for the actual V2 scan.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

structure BodyPoint (o : Origin) where
  frozen : Config
  variant : Config
  current : LexState
  cursor : Nat
  sync : Sync o frozen variant current cursor
  inside : cursor < o.finish
  frozenTodo : frozen.todo = .stmt Scan.body :: ScanSplit.marker o.finish cursor (frozenTail o)
  variantTodo : variant.todo = .stmt body :: marker o.finish cursor (variantTail o)

/-- A route either reaches pending returns in both scan scopes, or supplies a
new synchronized outer checkpoint with a strictly larger frozen cursor.
The source and target finite paths are the actual execution witnesses. -/
def BodyResult (o : Origin) (b : BodyPoint o) : Prop :=
  (∃ f v, Path lexerS3 o.af b.frozen f ∧ Path shapeProgram o.av b.variant v ∧
    Returned f ∧ Returned v) ∨
  ∃ h : Header o, Path lexerS3 o.af b.frozen h.frozen ∧
    Path shapeProgram o.av b.variant h.variant ∧ b.cursor < h.cursor

def Route (select : Nat → Nat → Prop) : Prop :=
  ∀ (o : Origin) (b : BodyPoint o),
    select (byteAt o.af b.frozen.state.mem b.cursor) (byteAt o.af b.frozen.state.mem (b.cursor+1)) →
    BodyResult o b

def White (byte _ : Nat) : Prop := spaceByte byte = true

def Comment (byte next : Nat) : Prop :=
  spaceByte byte = false ∧ byte = 47 ∧ next = 47

def Identifier (byte next : Nat) : Prop :=
  spaceByte byte = false ∧ ¬(byte = 47 ∧ next = 47) ∧ ScanSplit.IdentifierPunctuation byte

def Decimal (byte next : Nat) : Prop :=
  spaceByte byte = false ∧ ¬(byte = 47 ∧ next = 47) ∧ digitByte byte = true

def Quoted (byte next : Nat) : Prop :=
  spaceByte byte = false ∧ ¬(byte = 47 ∧ next = 47) ∧ ScanSplit.QuotedColor byte

/-- Only these token-route transports remain after outer-control assembly.
The changed leaves are explicit premises of the routes which can call them. -/
structure BodyRows : Prop where
  whitespace : Route White
  comment : Route Comment
  identifier : EmitRefines → IdentRefines → Route Identifier
  decimal : EmitRefines → Route Decimal
  quoted : EmitRefines → Route Quoted

theorem body_progress (rows : BodyRows) (emit : EmitRefines) (ident : IdentRefines)
    (o : Origin) (b : BodyPoint o) : BodyResult o b := by
  let byte := byteAt o.af b.frozen.state.mem b.cursor
  let next := byteAt o.af b.frozen.state.mem (b.cursor+1)
  by_cases white : spaceByte byte = true
  · exact rows.whitespace o b white
  · have nonwhite : spaceByte byte = false := Bool.eq_false_iff.mpr white
    by_cases comment : byte = 47 ∧ next = 47
    · exact rows.comment o b ⟨nonwhite,comment⟩
    · by_cases digit : digitByte byte = true
      · exact rows.decimal emit o b ⟨nonwhite,comment,digit⟩
      · by_cases quoted : ScanSplit.QuotedColor byte
        · exact rows.quoted emit o b ⟨nonwhite,comment,quoted⟩
        · exact rows.identifier emit ident o b ⟨nonwhite,comment,Bool.eq_false_iff.mpr digit,
            fun h => quoted (Or.inl h),fun h => quoted (Or.inr (Or.inl h)),
            fun h => quoted (Or.inr (Or.inr h))⟩

#print axioms body_progress
end S4Shape.V2.ScanProgress
