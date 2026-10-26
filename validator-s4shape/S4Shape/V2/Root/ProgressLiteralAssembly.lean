import S4Shape.V2.Root.ProgressLiteralRows

/-!
[inferred] Replay the already-proved frozen root stages, then use the literal
return proof. Source paths, variant paths and their fuel are kept independent.
-- @ref LLP 0002.003#118-s4-the-route — assemble per-instance replay over named root regions.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

/-- Each row produces a frozen path and its replay. Frozen stage contracts
supply the source witnesses; local replay retains their established facts. -/
theorem line_replayed (rows : RegionRows) (emit : EmitRefines) (scan : ScanRefines)
    (af av : EntryInput) (context : ReplayContext af av)
    (h : RootSplit.Head) (d : Config) (inv : RootSplit.HeaderInv af h) (pair : HeaderPair af h d) :
    ∃ c u, RootSplit.Path af h.c c ∧ Nonempty (ReplayPrefix av d u) ∧ ProgressPair af h.s.base c u := by
  obtain ⟨c,v,front,⟨physical⟩,paired⟩ := rows.physical emit scan af av context h d inv pair
  rcases paired with completed | ⟨l,header,ready,linePair⟩
  · exact ⟨c,v,front,⟨physical⟩,completed⟩
  · obtain ⟨t,s,depth,w,copied,saved,⟨snapshot⟩,snapshotPair⟩ :=
      rows.snapshot emit scan af av context c l v ready linePair
    obtain ⟨u,after,count,refusal,badCol,x,scanned,scannedReady,⟨scanPrefix⟩,scannedPair⟩ :=
      rows.indentationScan emit scan af av context t l s depth w saved snapshotPair
    have finished : ∃ z y, RootSplit.Path af u z ∧ Nonempty (ReplayPrefix av x y) ∧
        ProgressPair af l.header.s.base z y := by
      by_cases zero : refusal = 0
      · exact rows.structural emit scan af av context
          u l after count depth refusal badCol x scannedReady zero scannedPair
      · exact rows.recovery emit scan af av context
          u l after count depth refusal badCol x scannedReady zero scannedPair
    obtain ⟨z,y,rest,⟨last⟩,progress⟩ := finished
    exact ⟨z,y,front.trans (copied.trans (scanned.trans rest)),
      ⟨physical.trans (snapshot.trans (scanPrefix.trans last))⟩,by simpa only [header] using progress⟩

/-- The measure and all source resource reasoning are the frozen proof's
n-base induction. The literal side only concatenates protected prefixes. -/
theorem outer_replayed (rows : RegionRows) (emit : EmitRefines) (scan : ScanRefines)
    (af av : EntryInput) (context : ReplayContext af av) :
    ∀ h d, RootSplit.HeaderInv af h → HeaderPair af h d →
      ∃ t u, RootSplit.Path af h.c t ∧ Nonempty (ReplayPrefix av d u) ∧
        RootSplit.Exited af t ∧ ExitedPair af t u := by
  suffices ∀ rank h d, af.n-h.s.base = rank → RootSplit.HeaderInv af h → HeaderPair af h d →
      ∃ t u, RootSplit.Path af h.c t ∧ Nonempty (ReplayPrefix av d u) ∧
        RootSplit.Exited af t ∧ ExitedPair af t u by
    intro h d inv pair
    exact this _ h d rfl inv pair
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h d rankEq inv pair
    obtain ⟨c,v,path,⟨prefix_⟩,progress⟩ := line_replayed rows emit scan af av context h d inv pair
    rcases progress with ⟨exited,exitPair⟩ | ⟨next,nextInv,same,advanced,nextPair⟩
    · exact ⟨c,v,path,⟨prefix_⟩,exited,exitPair⟩
    · have bounded : next.s.base ≤ af.n := nextInv.1.2.1.2.2.2.2.1
      have decrease : af.n-next.s.base < rank := by omega
      obtain ⟨t,u,rest,⟨tail⟩,exited,exitPair⟩ :=
        ih (af.n-next.s.base) decrease next v rfl nextInv nextPair
      exact ⟨t,u,path.trans (by simpa only [same] using rest),⟨prefix_.trans tail⟩,exited,exitPair⟩

/-- A completed frozen run survives removal of any actual nonhalting prefix. -/
theorem frozen_remainder (c t : Config) (count fuel : Nat) (result : Result)
    (path : Steps lexerS3 count c t) (executed : run lexerS3 fuel c = result)
    (returned : ∃ values, result.outcome = .returned values) :
    run lexerS3 (fuel-count) t = result := by
  have complete : (run lexerS3 fuel c).outcome ≠ .exhausted := by
    rw [executed]
    obtain ⟨values,h⟩ := returned
    rw [h]; intro impossible; cases impossible
  have short := steps_shorter_than_completion lexerS3 c t count fuel path complete
  calc
    run lexerS3 (fuel-count) t = run lexerS3 (count+(fuel-count)) c := (path.run_eq _).symm
    _ = result := by rw [Nat.add_sub_of_le (Nat.le_of_lt short)]; exact executed

theorem certified_replay_of_regions (rows : RegionRows) (emit : EmitRefines) (scan : ScanRefines) :
    CertifiedReplay := by
  intro af av c d pre entries same contract pools started frozen
  have context := replay_context_of_entry af av c d pre entries same contract pools
  obtain ⟨v,⟨scalars⟩,ready⟩ := initial_scalars af av c d pre entries started
  obtain ⟨h,w,init,inv,⟨stores⟩,headPair⟩ := rows.initialStores af av c d pre entries same contract pools started v ready
  obtain ⟨t,u,loop,⟨body⟩,exited,exitPair⟩ := outer_replayed rows emit scan af av context h w inv headPair
  obtain ⟨e,f,finish,eofReady,⟨eof⟩,eofPair⟩ := rows.eof emit scan af av context t u exited exitPair
  let path := init.trans (loop.trans finish)
  have remaining := frozen_remainder c e path.count frozen.fuel frozen.result path.steps
    frozen.run ⟨frozen.values,frozen.returned⟩
  obtain ⟨returnPair⟩ := return_pair_of_eof af e f eofReady eofPair
  obtain ⟨tail⟩ := return_replay af av e f returnPair (frozen.fuel-path.count) frozen.result remaining
    ⟨frozen.values,frozen.returned⟩
  exact ⟨tail.prepend (scalars.trans (stores.trans (body.trans eof)))⟩

theorem replay_rows_of_regions (rows : RegionRows) : Rows :=
  replay_rows_of_certified (certified_replay_of_regions rows)

/-- Exact SemanticRows.rootProgress type. RegionRows is still explicit until
the seven named nonterminal regions have been proved. -/
theorem root_progress_of_regions (rows : RegionRows) : EmitRefines → ScanRefines → RootCompletes :=
  root_progress_of_certified_replay (certified_replay_of_regions rows)

#print axioms line_replayed
#print axioms outer_replayed
#print axioms certified_replay_of_regions
#print axioms root_progress_of_regions
end S4Shape.V2.RootProgress.Literal
