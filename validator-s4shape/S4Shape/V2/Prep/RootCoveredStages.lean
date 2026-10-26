import S4Shape.V2.Prep.RootEofResources
import S4Shape.V2.Prep.SourceAssembly

-- @ref LLP 0002.003#118-s4-the-route — one outer-loop induction derives all four root source rows from local S3 stage coverage; EOF is supplied internally.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768

def RootInitializationResources : Prop :=
  ∀ a entry, RootPre a entry → ∃ h, RootCoveredPath a entry entry h.c ∧ HeaderInv a h

def RootPhysicalResources : Prop :=
  ∀ a entry, RootPre a entry → ∀ h, HeaderInv a h → RootSourceAt entry h.c →
    ∃ c, RootCoveredPath a entry h.c c ∧
      (Progressed a h.s.base c ∨ ∃ l, l.header = h ∧ LineReady a c l)

def RootSnapshotResources : Prop :=
  ∀ a entry, RootPre a entry → ∀ c l, LineReady a c l → RootSourceAt entry c →
    ∃ t s depth, RootCoveredPath a entry c t ∧ SnapshotReady a t l s depth

def RootIndentationResources : Prop :=
  ∀ a entry, RootPre a entry → ∀ c l s depth, SnapshotReady a c l s depth → RootSourceAt entry c →
    ∃ t after count refusal badCol, RootCoveredPath a entry c t ∧ ScannedReady a t l after count depth refusal badCol

def RootRecoveryResources : Prop :=
  ∀ a entry, RootPre a entry → ∀ c l s count depth refusal badCol,
    ScannedReady a c l s count depth refusal badCol → refusal ≠ 0 → RootSourceAt entry c →
      ∃ t, RootCoveredPath a entry c t ∧ Progressed a l.header.s.base t

def RootStructuralResources : Prop :=
  ∀ a entry, RootPre a entry → ∀ c l s count depth refusal badCol,
    ScannedReady a c l s count depth refusal badCol → refusal = 0 → RootSourceAt entry c →
      ∃ t, RootCoveredPath a entry c t ∧ Progressed a l.header.s.base t

structure RootStageResourceRows : Prop where
  initialization : RootInitializationResources
  physical : RootPhysicalResources
  snapshot : RootSnapshotResources
  indentation : RootIndentationResources
  recovery : RootRecoveryResources
  structural : RootStructuralResources

theorem root_covered_line (rows : RootStageResourceRows) (pre : RootPre a entry)
    (h : Head) (inv : HeaderInv a h) (source : RootSourceAt entry h.c) :
    ∃ c, RootCoveredPath a entry h.c c ∧ Progressed a h.s.base c := by
  obtain ⟨c,front,result⟩ := rows.physical a entry pre h inv source
  rcases result with complete | ⟨l,header,lineReady⟩
  · exact ⟨c,front,complete⟩
  · obtain ⟨t,s,depth,copied,saved⟩ := rows.snapshot a entry pre c l lineReady (source.after front)
    obtain ⟨u,after,count,refusal,badCol,scanned,ready⟩ := rows.indentation a entry pre t l s depth saved
      ((source.after front).after copied)
    have uSource := ((source.after front).after copied).after scanned
    have next : ∃ v, RootCoveredPath a entry u v ∧ Progressed a l.header.s.base v := by
      by_cases zero : refusal = 0
      · exact rows.structural a entry pre u l after count depth refusal badCol ready zero uSource
      · exact rows.recovery a entry pre u l after count depth refusal badCol ready zero uSource
    obtain ⟨v,finished,progress⟩ := next
    exact ⟨v,front.trans (copied.trans (scanned.trans finished)),by simpa only [header] using progress⟩

theorem root_covered_outer (rows : RootStageResourceRows) (pre : RootPre a entry) :
    ∀ h, HeaderInv a h → RootSourceAt entry h.c →
      ∃ t, RootCoveredPath a entry h.c t ∧ Exited a t := by
  suffices ∀ rank h, a.n-h.s.base = rank → HeaderInv a h → RootSourceAt entry h.c →
      ∃ t, RootCoveredPath a entry h.c t ∧ Exited a t by
    intro h inv source
    exact this _ h rfl inv source
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq inv source
    obtain ⟨c,path,progress⟩ := root_covered_line rows pre h inv source
    rcases progress with exited | ⟨next,nextInv,same,advanced⟩
    · exact ⟨c,path,exited⟩
    · have bounded : next.s.base ≤ a.n := nextInv.1.2.1.2.2.2.2.1
      have decrease : a.n-next.s.base < rank := by omega
      have nextSource : RootSourceAt entry next.c := by rw [same]; exact source.after path
      obtain ⟨t,rest,exited⟩ := ih (a.n-next.s.base) decrease next rfl nextInv nextSource
      subst c
      exact ⟨t,path.trans rest,exited⟩

theorem root_source_resources_of_stage_rows (rows : RootStageResourceRows) : RootSourceResources := by
  apply root_resources_of_covered_path
  intro a entry pre
  obtain ⟨h,initialized,inv⟩ := rows.initialization a entry pre
  have source : RootSourceAt entry entry := ⟨0,.refl _,rfl⟩
  obtain ⟨e,loop,exited⟩ := root_covered_outer rows pre h inv (source.after initialized)
  obtain ⟨t,finished,ready⟩ := root_eof_resource_step pre ((source.after initialized).after loop) exited
  exact ⟨t,initialized.trans (loop.trans finished),ready⟩

theorem root_call_sites_of_stage_rows (interface : SameInterface q) (lookups : PreparedLookups q)
    (rows : RootStageResourceRows) :
    CallSites q (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_call_sites_of_resources interface lookups (root_source_resources_of_stage_rows rows)

theorem lite_root_call_sites_of_stage_rows (rows : RootStageResourceRows) :
    CallSites Lite.program (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_call_sites_of_stage_rows Lite.interface lite_prepared_lookups rows

theorem lite_call_sites_of_stage_rows (scan : ScanSourceResources) (root : RootStageResourceRows) :
    CallSites Lite.program vendorRow (Sync (fun _ _ _ => False) []) Bool
      (vendorCallees V2.shapeIdent) (fun _ => True) ∧
    CallSites Lite.program Lite.scanRow (Sync scanWritesFor scanMutable) Lite.ScanCall Lite.scanCallees (fun _ => True) ∧
    CallSites Lite.program (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
      Lite.RootCall Lite.rootCallees (fun _ => True) :=
  lite_call_sites_of_resources scan (root_source_resources_of_stage_rows root)

#print axioms root_source_resources_of_stage_rows
#print axioms lite_root_call_sites_of_stage_rows
#print axioms lite_call_sites_of_stage_rows
end S4Shape.Callee
