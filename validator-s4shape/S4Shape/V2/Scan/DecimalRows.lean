import S4Shape.V2.Scan.LoadedRows
import S4Shape.V2.Scan.DecimalEntryCode

/-!
[inferred] The decimal row is split around its now-closed numeric interior.
The entry residual ends at the real numeric arm; the tail residual starts at
the real overflow conditional and includes helper substitution and commit.
-- @ref LLP 0002.003#115-for-ccheever — retain exact smaller obligations when a bounded route attempt remains open.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

def commitTasks (rest : List Task) : List Task :=
  .stmt classification :: .stmt increment :: .stmt emission :: rest

/-- Entry configurations are bases for the two real arm tasks, with the same
cursor and initialized begin. No numeric execution is an entry premise. -/
structure EntryPoint (o : Origin) (b : BodyPoint o) (r : LoadedPoint o b) where
  frozen : Config
  variant : Config
  sync : Sync o frozen variant b.current b.cursor
  beginF : Inputs frozen [("begin@1610",u64 b.cursor)]
  beginV : Inputs variant [("begin@1610",u64 b.cursor)]
  frozenTodo : frozen.todo = ScanSplit.commitTasks (ScanSplit.marker o.finish b.cursor (frozenTail o))
  variantTodo : variant.todo = commitTasks (marker o.finish b.cursor (variantTail o))
  frozenPath : Path lexerS3 o.af r.frozen {frozen with todo := .stmt ScanDecimal.arm :: frozen.todo}
  variantPath : Path shapeProgram o.av r.variant {variant with todo := .stmt arm :: variant.todo}

def EntryReplay : Prop :=
  ∀ (o : Origin) (b : BodyPoint o) (r : LoadedPoint o b),
    Decimal (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) → Nonempty (EntryPoint o b r)

def TailResult (o : Origin) (b : BodyPoint o) (t u : Config) : Prop :=
  (∃ f v, Path lexerS3 o.af t f ∧ Path shapeProgram o.av u v ∧ Returned f ∧ Returned v) ∨
  ∃ h : Header o, Path lexerS3 o.af t h.frozen ∧ Path shapeProgram o.av u h.variant ∧ b.cursor < h.cursor

/-- Only overflow plus kind/classification/increment/emission remain after the
proved paired numeric prefix. This hypothesis contains no numeric run premise
that the assembly has not already supplied as a proved witness. -/
def TailReplay : Prop :=
  ∀ (o : Origin) (b : BodyPoint o) (r : LoadedPoint o b) (entry : EntryPoint o b r) (t u : Config),
    Decimal (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) →
    NumberReplayResult o entry.frozen entry.variant b.cursor t u → TailResult o b t u

structure Rows : Prop where
  entry : EntryReplay
  tail : EmitRefines → TailReplay

theorem decimal_loaded_of_rows (rows : Rows) (emit : EmitRefines) : LoadedRoute Decimal := by
  intro o b r selected
  obtain ⟨entry⟩ := rows.entry o b r selected
  obtain ⟨t,u,numeric⟩ := number_prefix_pair entry.sync entry.beginF entry.beginV
  have prefixF := entry.frozenPath.trans numeric.frozenPath
  have prefixV := entry.variantPath.trans numeric.variantPath
  rcases rows.tail emit o b r entry t u selected numeric with stopped | advanced
  · obtain ⟨f,v,pathF,pathV,returnedF,returnedV⟩ := stopped
    exact Or.inl ⟨f,v,prefixF.trans pathF,prefixV.trans pathV,returnedF,returnedV⟩
  · obtain ⟨h,pathF,pathV,larger⟩ := advanced
    exact Or.inr ⟨h,prefixF.trans pathF,prefixV.trans pathV,larger⟩

#print axioms decimal_loaded_of_rows
end S4Shape.V2.ScanProgress.Decimal
