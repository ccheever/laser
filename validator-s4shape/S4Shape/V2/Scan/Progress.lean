import S4Shape.V2.Scan.Initialization
import S4Shape.V2.Scan.Rows

/-!
[inferred] Proved scan-progress assembly: two real entry prefixes, paired
checked loop admissions, decreasing frozen cursors, and scope-local returns.
Token-route simulations remain parameters; the literal syntax certificates are closed.
-- @ref LLP 0002.003#115-for-ccheever — a bounded proof attempt reports exact smaller residuals without admissions.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def Finished (o : Origin) (f v : Config) : Prop := Returned f ∧ Returned v

theorem header_progress (code : CodeRows) (rows : BodyRows)
    (emit : EmitRefines) (ident : IdentRefines) (o : Origin) (h : Header o) :
    (∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished o f v) ∨
    ∃ next : Header o, Path lexerS3 o.af h.frozen next.frozen ∧
      Path shapeProgram o.av h.variant next.variant ∧ h.cursor < next.cursor := by
  obtain ⟨f,v,prefixF,prefixV,sync,todoF,todoV⟩ := admission_pair code o h
  by_cases inside : h.cursor < o.finish
  · have fTodo : f.todo = .stmt Scan.body :: ScanSplit.marker o.finish h.cursor (frozenTail o) := by
      simpa only [inside,ite_true] using todoF
    have vTodo : v.todo = .stmt body :: marker o.finish h.cursor (variantTail o) := by
      simpa only [inside,ite_true] using todoV
    let b : BodyPoint o := ⟨f,v,h.current,h.cursor,sync,inside,fTodo,vTodo⟩
    rcases body_progress rows emit ident o b with finished | advanced
    · obtain ⟨t,u,pathF,pathV,returnedF,returnedV⟩ := finished
      exact Or.inl ⟨t,u,prefixF.trans pathF,prefixV.trans pathV,returnedF,returnedV⟩
    · obtain ⟨next,pathF,pathV,larger⟩ := advanced
      exact Or.inr ⟨next,prefixF.trans pathF,prefixV.trans pathV,larger⟩
  · have fTodo : f.todo = frozenTail o := by simpa only [inside,ite_false] using todoF
    have vTodo : v.todo = variantTail o := by simpa only [inside,ite_false] using todoV
    exact Or.inl ⟨f,v,prefixF,prefixV,
      ⟨[.lit (u32 0)],o.frozen.todo,[u32 0],fTodo,rfl⟩,
      ⟨[.lit (u32 0)],o.variant.todo,[u32 0],vTodo,rfl⟩⟩

/-- The induction is on the frozen cursor rank, independently of either
interpreter fuel. Each back edge contains both real finite execution chunks. -/
theorem loop_pair (code : CodeRows) (rows : BodyRows) (emit : EmitRefines) (ident : IdentRefines)
    (o : Origin) (h : Header o) :
    ∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished o f v := by
  suffices ∀ rank (h : Header o), o.finish-h.cursor = rank →
      ∃ f v, Path lexerS3 o.af h.frozen f ∧ Path shapeProgram o.av h.variant v ∧ Finished o f v by
    exact this _ h rfl
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq
    rcases header_progress code rows emit ident o h with finished | advanced
    · exact finished
    · obtain ⟨next,pathF,pathV,larger⟩ := advanced
      have nextBound := next.sync.cursor_bound
      have smaller : o.finish-next.cursor < rank := by omega
      obtain ⟨f,v,tailF,tailV,finished⟩ := ih (o.finish-next.cursor) smaller next rfl
      exact ⟨f,v,pathF.trans tailF,pathV.trans tailV,finished⟩

end S4Shape.V2.ScanProgress

namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- Exact replacement for SemanticRows.scanProgress from the five remaining
body-transport subrows, using the closed literal syntax certificates. -/
theorem scan_progress_of_rows (rows : ScanProgress.BodyRows)
    (emit : EmitRefines) (ident : IdentRefines) :
    Completes LaserFragment.fn_934 shapeScan ScanPre := by
  intro af av c d pre entries same contract pools
  obtain ⟨s,start,finish,available,_,ready,inputs⟩ := pre
  let o : ScanProgress.Origin := ⟨af,av,c,d,s,start,finish,available,ready,inputs,entries,same,contract,pools⟩
  obtain ⟨h,initialF,initialV⟩ := ScanProgress.initialization_pair ScanProgress.code_rows o
  obtain ⟨f,v,pathF,pathV,returnedF,returnedV⟩ := ScanProgress.loop_pair ScanProgress.code_rows rows emit ident o h
  exact ScanProgress.paired_runs_of_paths (initialF.trans pathF) (initialV.trans pathV) returnedF returnedV

#print axioms scan_progress_of_rows
#print axioms ScanProgress.loop_pair
end S4Shape.V2
