-- @ref LLP 0049.019.007#derive-the-caller-obligations
import Invoke
import Continue
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
variable {c : Case} {q : Fin 4294967296} {s : State} {base mark : Nat}

theorem through {how : Channel} {bytes : Nat} (contract : Supplies how caller.ops bytes)
    (stack : bytes%16 = 0)
    (aligned : base%16 = 0) (room : Separated caller linkedEntries base (base+bytes) (area c))
    (lrOk : ReturnLink s) (entry : readyFor c s) (pos : W (s.r 7) = q.val) (mark : Nat) :
    ∃ t, Run caller linkedEntries base (area c) (sourceCpu c s base mark bytes) t ∧
      t.mem = delivered c q mark := by
  obtain ⟨a,pre,align,mem,link,ready,supplyArgs⟩ :=
    contract s base caller.origin (original c mark) aligned
      (by rw [entry.1.line]; change 8192 < _; decide)
      (by rw [entry.2.1]) (by rw [entry.2.1]; decide)
  have init := ready c entry
  obtain ⟨_,_,_,_,_,_,_,pc,t,run,empty,d,b,o,k,u,f,addr,val,last,ret,status,res,kept,extra⟩ :=
    (free init).producerRun
  have access : Access (area c) (start (input c) 10000) a := by
    refine ⟨init.2.2,fun p x dataAt => ⟨initialArea dataAt,?_⟩⟩
    change (data c).memory p = some x at dataAt
    simp [mem,original,marked,dataAt]
  have call := Leaf.wide (a:=writer) rfl access (edits c)
    (by change area c 10000; exact ⟨by decide,.inr (.inr (by decide))⟩)
    (by change area c 10004; exact ⟨by decide,.inr (.inr (by decide))⟩)
    (separateResult c) run empty f addr val last ret res
  rw [mem] at call
  change Leaf _ _ _ (a.back u (applyWrites (applyWrites (marked mark (data c).memory)
    (logFor c)) (Edit.pairW 10000 (value c) (value c / 4294967296)))) (logFor c) at call
  rw [commute,commute] at call
  have searches := (free init).searches q
  let m := marked mark (view c q).env.read
  have read : (view c q).env.read 10004 = some (view c q).n := searches.2.1
  have count : countFrom how u (view c q).n = (view c q).n := by
    cases how
    · have reg : X (u.r 8) = value c := of_decide_eq_true extra
      simp only [countFrom,reg,view,nextInput,Wide.decoded]
      rfl
    · exact Nat.mod_eq_of_lt (view c q).used32
  obtain ⟨j,post,h⟩ := supplyArgs u m (view c q).n (by rw [entry.2.1]; simp [m,marked,read])
  rw [kept.bank_eq] at post
  have args : Search.Args (view c q) j.regs :=
    ⟨h.line.trans entry.1.line,h.cap.trans entry.1.cap,h.used.trans count,h.pos.trans pos,
     h.out.trans (congrArg (· + 8) entry.2.1),h.free⟩
  obtain ⟨_,_,_,v,run2,ret2,zero,result,preserved⟩ := (searches.2.2.2.2 _ args).2.2
  have openSearch : Access (area c) (restrict (view c q)) j := by
    refine ⟨h.free,fun p x dataAt => ?_⟩
    obtain ⟨ok,hp⟩ := searchArea dataAt
    exact ⟨ok,by simp [h.mem,m,marked,hp]⟩
  have tail : Leaf (area c) mainEntry j (j.back v (delivered c q mark)) [] := by
    have finish := Leaf.narrow (a:=mainEntry) rfl openSearch
      (by change area c 10008; exact ⟨by decide,.inr (.inr (by decide))⟩) run2 ret2 result
    rw [h.mem] at finish
    exact finish
  -- @ref LLP 0049.017.010.002#revised-experiment
  -- Same step as the repeated scalar call, here with a wide edited leaf.
  have back := (preserved.1 30 (by decide +kernel)).trans h.link
  have final := Link.stable (a:=mainEntry) (by decide +kernel) preserved
  have path : Continues base (area c) linkedEntries caller.origin caller.ops
      (sourceCpu c s base mark bytes) (s.r 30) (fun t => t = j.back v (delivered c q mark)) := by
    refine nextCall (a:=writer) (by unfold invokes; decide +kernel) (List.Mem.tail _ (.head _))
      pre align call ⟨(kept.1 30 (by decide +kernel)).trans link,status⟩
      (Link.stable (a:=writer) (by decide +kernel) kept) ?_
    exact lastCall (a:=mainEntry) (by unfold tails; decide +kernel) (.head _)
      post (by rw [h.top]; omega) tail back
      ⟨final.1,final.2.1,fun bad => by contradiction⟩ rfl
  obtain ⟨_,log,exec,stableRegs,rfl⟩ := path
  exact ⟨_,⟨log,callerWords,room,fullArea c mark,rfl,exec,h.top,h.released,
    (preserved.1 29 (by decide +kernel)).trans h.frame,back,zero,lrOk,stableRegs⟩,rfl⟩

#print axioms through
end Line.Edit.Joint
