import S4Shape.V2.Prep.Assemblies
import Validator.Showcase.LexerCore.ScanCommit.Step

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's classification/argument prefix to construct the original emit admission at its real source checkpoint.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {initial current : LexState}
  {start finish cursor next available kind depth : Nat} {origin c : Config}

 theorem scan_emit_checkpoint
    (entry : Config) (entryReady : ScanReady a entry initial start finish available)
    (entryInputs : Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (candidate : Candidate a origin c initial current start finish cursor next available kind depth)
    (todo : c.todo = commitTasks (marker finish cursor (.stmt (.ret [.lit (u32 0)]) :: entry.todo))) :
    ∃ p, Path a initial start finish c p ∧ p.frame = c.frame ∧ p.state.nextCell = c.state.nextCell ∧
      EmitSiteFacts .scan a entry p (scanWritesFor a entry) := by
  rcases candidate with ⟨inv,flags,initialBounds,live,src,tokens,pool,tokPrefix,advance,nextBound,kindBound,depthBound,inputs⟩
  obtain ⟨oldSrc,oldTokens,oldPool,bounded,startBound,cursorBound,finishBound,nref,line,base,
    seen,depthCharge,count,oldInputs,oldBad,oldPrefix,credit,room,tail⟩ := inv
  have maxInput : a.n ≤ 16777214 := src.1.1.1
  have initialDepth := initialBounds.1
  have initialBase := initialBounds.2
  have baseBound : current.base ≤ cursor := by omega
  have cursorInside : cursor < finish := by omega
  obtain ⟨p,prepared,pLive,pFrame,pEffect,pInputs,pTodo⟩ := Commit.prepare a c initial current start finish cursor next kind depth
    (marker finish cursor (.stmt (.ret [.lit (u32 0)]) :: entry.todo)) live inputs (by omega) (by omega) baseBound (by omega) todo
  let s := Commit.preEmit current kind depth
  have sInputs : Inputs p (s.values "s@1319") := pInputs.append.1.append.1
  have arguments : Inputs p (Commit.args kind cursor next current.base) := pInputs.append.2
  have pPrefix : TokenPrefix a p current.ntok := tokenPrefix_of_same_bytes tokPrefix pEffect.2.1 pEffect.2.2.1
  obtain ⟨completedBounded,afterSeen,afterDepth⟩ := completed_token_bounded a initial current start finish cursor next kind depth
    bounded nref initialDepth startBound advance nextBound finishBound seen depthCharge depthBound kindBound credit room
  have sBounded : s.Bounded a := by
    rcases completedBounded with ⟨ntokBound,nrefBound,depthLimit,lineLimit,baseLimit,seenLimit,firstLimit,secondLimit⟩
    exact ⟨bounded.1,nrefBound,depthLimit,lineLimit,baseLimit,seenLimit,firstLimit,secondLimit⟩
  have covered : ∀ addr, TokenRange a current.ntok (if current.nref = 0 then 1 else 0) addr → scanWritesFor a entry addr := by
    rw [V2.ScanMemory.scan_writes_eq entryReady entryInputs]
    intro addr wrote
    by_cases enabled : current.nref = 0
    · have initialEnabled : initial.nref = 0 := by omega
      have charge : current.ntok-initial.ntok ≤ cursor-start := by simp [initialEnabled] at count; omega
      exact scan_emit_subrange a initial.ntok start cursor finish current.ntok startBound cursorInside
        charge (by omega) addr (by simpa [enabled] using wrote)
    · simp [enabled,TokenRange,ByteRange] at wrote
      omega
  refine ⟨p,prepared,pFrame,pEffect.1,⟨s,kind,cursor,next,cursor-current.base+1,available-(current.ntok-initial.ntok),
    "$callArgument422","$callArgument423","$callArgument424","$callArgument429",sBounded,pPrefix,credit,kindBound,
    by omega,by omega,by omega,by omega,(fun _ => by omega),sInputs,?_,?_,?_,?_,?_,covered⟩⟩
  · exact arguments ("$callArgument422",u32 kind) (by simp [Commit.args])
  · exact arguments ("$callArgument423",u64 cursor) (by simp [Commit.args])
  · exact arguments ("$callArgument424",u64 next) (by simp [Commit.args])
  · exact arguments ("$callArgument429",u64 (cursor-current.base+1)) (by simp [Commit.args])
  · refine ⟨⟨"lexer.lsr",185,5,[]⟩,_,[.loopNext prep condition annotation body [finish-cursor],.stmt (.ret [.lit (u32 0)])],pTodo,rfl,by simp⟩

#print axioms scan_emit_checkpoint
end S4Shape.Callee
