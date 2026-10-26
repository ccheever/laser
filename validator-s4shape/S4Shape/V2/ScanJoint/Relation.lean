import S4Shape.V2.ScanValues.Literal
import S4Shape.V2.ScanMemory.RouteReplay
import S4Shape.V2.ScanMemory.CallTrace

-- @ref LLP 0002.003#118-s4-the-route — decision 11 (LLP 0002.003.001 §3): one scan replay retains values, ordered writes and cell effects.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Origin Sync Header BodyPoint Path)
open ScanMemory (Trace Write CellEffect)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- The two paths share an ordered list of actual typed stores. Reads and
private scalar preparation may stutter independently. -/
structure PairedPath (o : ScanProgress.Origin) (c d f v : Config) : Prop where
  frozen : Path lexerS3 o.af c f
  variant : Path shapeProgram o.av d v
  stores : ∃ ws, Trace c.state f.state ws ∧ Trace d.state v.state ws

theorem PairedPath.refl (o : ScanProgress.Origin) (c d : Config) : PairedPath o c d c d :=
  ⟨Path.refl _ _ _,Path.refl _ _ _,[],.refl _,.refl _⟩

theorem PairedPath.trans (first : PairedPath o c d f v)
    (second : PairedPath o f v t u) : PairedPath o c d t u := by
  obtain ⟨xs,xf,xv⟩ := first.stores
  obtain ⟨ys,yf,yv⟩ := second.stores
  exact ⟨first.frozen.trans second.frozen,first.variant.trans second.variant,
    xs ++ ys,xf.trans yf,xv.trans yv⟩

/-- Early returns keep the scalar sites, public initialized bytes, bounded
writes, the variant cell frame and all five protected formal reads. -/
structure Finished (o : ScanProgress.Origin) (f v : Config) : Prop where
  values : ScanValues.Replay.Finished f v
  memory : ScanMemory.RouteReplay.Finished o f v
  cells : CellEffect shapeScan o.variant v scanMutable

def BodyResult (o : ScanProgress.Origin) (b : BodyPoint o) : Prop :=
  (∃ f v, PairedPath o b.frozen b.variant f v ∧ Finished o f v) ∨
  ∃ h : Header o, PairedPath o b.frozen b.variant h.frozen h.variant ∧ b.cursor < h.cursor

def Route (select : Nat → Nat → Prop) : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o),
    select (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) → BodyResult o b

theorem natural_finish (sync : Sync o f v current cursor)
    (todoF : f.todo = ScanProgress.frozenTail o)
    (todoV : v.todo = ScanProgress.variantTail o) : Finished o f v :=
  ⟨ScanValues.Replay.finished_success sync todoF todoV,
    ScanMemory.RouteReplay.natural_finish sync todoF todoV,
    CellEffect.of_effect sync.variantEffect⟩

theorem BodyResult.values (result : BodyResult o b) : ScanValues.Replay.BodyResult o b := by
  rcases result with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,path.frozen,path.variant,finish.values⟩
  · exact Or.inr ⟨h,path.frozen,path.variant,larger⟩

theorem BodyResult.memory (result : BodyResult o b) : ScanMemory.RouteReplay.BodyResult o b := by
  rcases result with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,path.frozen,path.variant,finish.memory⟩
  · exact Or.inr ⟨h,path.frozen,path.variant,larger⟩

theorem Route.values (route : Route select) : ScanValues.Replay.Route select :=
  fun o b selected => (route o b selected).values

theorem Route.memory (route : Route select) : ScanMemory.RouteReplay.Route select :=
  fun o b selected => (route o b selected).memory

theorem Route.progress (route : Route select) : ScanProgress.Route select :=
  route.values.progress

#print axioms PairedPath.trans
#print axioms Route.values
#print axioms Route.memory
#print axioms Route.progress
end S4Shape.V2.ScanJoint
