import Validator.Showcase.LexerCore.RootIndentScan.Ledger

/-!
[observed] The root's exact descriptors expose source, tokens, both scratch
partitions and the threshold pool; pool existence follows from InputContract.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — inherited contractual regions at the scan boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
set_option maxRecDepth 8192

 theorem root_source (h : RootBuffers a c) : Source a c := by
  refine ⟨h.1,?_⟩
  simp only [Frame.buffer,h.2]
  rfl

 theorem root_tokens (h : RootBuffers a c) : Tokens a c := by
  refine ⟨h.1,?_⟩
  simp only [Frame.buffer,h.2]
  rfl

 theorem root_pool (h : RootBuffers a c) : Pool a c := by
  have pools := h.1.1.2.2.2.2.2.2.2.2.2
  let pool := lexerS3.constants[0]'(by decide)
  have member : pool ∈ lexerS3.constants := List.mem_cons_self
  have poolName : pool.name = "$threshold" := rfl
  simp only [poolsMatch,Bool.and_eq_true] at pools
  have all := pools.2
  have matched := List.all_eq_true.mp all pool member
  cases found : a.pools.find? (·.name == "$threshold") with
  | none =>
    rw [poolName,found] at matched
    contradiction
  | some placement =>
    have member := List.mem_of_find?_eq_some found
    have name : placement.name = "$threshold" := by
      have test := @List.find?_some _ (fun p => p.name == "$threshold") placement a.pools found
      exact of_decide_eq_true test
    refine ⟨h.1,placement,member,name,?_⟩
    have regions : poolRegions lexerS3 a =
        (a.pools.find? (·.name == "$threshold")).toList.map
          (fun p => (⟨"$threshold",.constant,p.base,309,1,false⟩ : Region)) := by
      simp only [poolRegions,lexerS3,withFrameBytes,LaserFragment.program,List.filterMap_cons,
        List.filterMap_nil,found,Option.map_some,Option.toList_some,List.map_cons,List.map_nil]
      rfl
    simp only [Frame.buffer,h.2,entryBuffers,regions,found]
    rfl

 theorem root_levels (h : RootBuffers a c) : c.frame.buffer "levels" =
    .ok ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩ := by
  simp only [Frame.buffer,h.2]
  rfl

 theorem root_saved (h : RootBuffers a c) : c.frame.buffer "saved" =
    .ok ⟨"saved","saved",.saved,savedBase a,5793,"Level",true⟩ := by
  simp only [Frame.buffer,h.2]
  rfl

 theorem scan_ready (a : EntryInput) (c : Config) (l : Line) (s : LexState)
    (oldCount count : Nat) (facts : LineFacts a c l) (current : Current a c s count)
    (base : s.base = l.header.s.base) (depth : s.depth ≤ s.base)
    (line : s.line = l.header.s.line+1) (nref : s.nref = l.header.s.nref)
    (seen : s.seen = 0) (first : s.first = 0) (second : s.second = 0)
    (balance : Balances s oldCount count l.pos) :
    ScanReady a c s l.pos l.finish (l.finish-l.pos) := by
  rcases facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,
    nonspace,noncomment,lineInputs⟩
  have oldLine := header.1.2.2.2.1
  have oldNref := header.1.2.2.1
  exact ⟨root_source current.1,root_tokens current.1,root_pool current.1,
    current.2.2.2.1,by omega,by omega,posFinish,by omega,by omega,by omega,
    seen,first,second,nonspace,noncomment,current.2.2.2.2.2.1,
    scan_credit a s oldCount count l.pos l.finish balance (by omega) (by omega)
      current.1.1.1.2.1,Nat.le_refl _⟩

#print axioms root_pool
#print axioms scan_ready
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
