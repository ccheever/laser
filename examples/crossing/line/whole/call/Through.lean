-- @ref LLP 0049.019.007#revised-experiment
import Invoke
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192
variable {c : Case} {q : Fin 4294967296} {s : State} {base mark : Nat}

-- Each application exposes the actual return register, not merely
-- a witness that some run from the same source state was successful.
theorem produce (entry : readyFor c s) (q : Fin 4294967296) (base mark link : Nat) :
    ∃ u, Leaf (area c) writer ((before c s base mark).set 30 link) (pass c q s u base mark) ∧
      u.r 30 = link ∧ u.r 2 = 8192 ∧ u.r 6 = 10000 ∧ X (u.r 8) = value c ∧
      u.r 0 = 0 ∧ scratch.kept s u := by
  let a := (before c s base mark).set 30 link
  have init : readyFor c a.regs :=
    ⟨⟨entry.1.src,entry.1.len,entry.1.line,entry.1.cap,entry.1.used,entry.1.limit⟩,
      entry.2.1,entry.2.2⟩
  obtain ⟨_,_,_,_,_,_,_,pc,t,run,empty,d,b,o,k,u,f,addr,val,last,ret,status,res,kept,extra⟩ :=
    (free init).producerRun
  have access : Access (area c) (start (input c) 10000) a := by
    refine ⟨init.2.2,fun p x dataAt => ⟨initialArea dataAt,?_⟩⟩
    change (data c).memory p = some x at dataAt
    change original c mark p = _
    simp [original,marked,dataAt]
  have call := Leaf.wide (a:=writer) rfl access (edits c)
    (by change area c 10000; exact ⟨by decide,.inr (.inr (by decide))⟩)
    (by change area c 10004; exact ⟨by decide,.inr (.inr (by decide))⟩)
    run empty f addr val last ret res
  change Leaf _ _ _ (a.back u (applyWrites (applyWrites (marked mark (data c).memory)
    (logFor c)) (Edit.pairW 10000 (value c) (value c / 4294967296)))) at call
  rw [commute,commute] at call
  have unchanged : scratch.kept s a.regs :=
    (scalarSet (d:=29) (f:=scratch) (by decide) base).chain (scalarSet (d:=30) (by decide) link)
  exact ⟨u,call,kept.1 30 (by decide +kernel),
    (kept.1 2 (by decide +kernel)).trans init.1.line,
    (kept.1 6 (by decide +kernel)).trans init.2.1,of_decide_eq_true extra,status,
    unchanged.chain (Link.stable (a:=writer) (by decide +kernel) kept)⟩

theorem through {reload clear : Bool} (ops : caller.ops = schedule reload clear)
    (safe : clear = true → reload = true)
    (aligned : base%16 = 0) (room : Separated caller linkedEntries base (base+32) (area c))
    (lrOk : ReturnLink s) (entry : readyFor c s) (pos : W (s.r 7) = q.val) (mark : Nat) :
    ∃ t, Run caller linkedEntries base (area c) (sourceCpu c s base mark) t ∧
      t.mem = delivered c q mark := by
  let link := caller.origin + 4*save.length + 4
  obtain ⟨u,first,back,line,out,used,status,initial⟩ := produce entry q base mark link
  have available (h : reload = false) : X ((overwritten clear u).r 8) = value c := by
    have no : clear = false := by
      cases clear
      · rfl
      · have k := safe rfl; rw [h] at k; contradiction
    rw [no]; exact used
  let b := second c q s (overwritten clear u) base mark
  have k := (free entry).searches q
  have args : Search.Args (view c q) b.regs := arguments entry pos _
  have search : Called (view c q) 10000 b.regs := k.2.2.2.2 _ args
  obtain ⟨_,_,_,v,run,ret,zero,result,preserved⟩ := search.2.2
  have access : Access (area c) (restrict (view c q)) b := by
    refine ⟨rfl,fun p x read => ?_⟩
    obtain ⟨ok,h⟩ := searchArea read
    exact ⟨ok,by change marked mark (view c q).env.read p = _; simp [marked,h]⟩
  have next : Leaf (area c) mainEntry b (b.back v (delivered c q mark)) :=
    .narrow (e:=restrict (view c q)) rfl access
      (by change area c 10008; exact ⟨by decide,.inr (.inr (by decide))⟩) run ret result
  have fp : v.r 29 = s.r 29 := preserved.1 29 (by decide +kernel)
  have lr : v.r 30 = s.r 30 := preserved.1 30 (by decide +kernel)
  have middle : scratch.kept u b.regs := by
    refine ⟨fun j ok => ?_,fun j _ => by cases clear <;> rfl,fun bad => by contradiction⟩
    simp [scratch] at ok
    have diff : j ≠ 0 ∧ j ≠ 1 ∧ j ≠ 2 ∧ j ≠ 3 ∧ j ≠ 4 ∧ j ≠ 8 := by omega
    cases clear <;> simp [b,second,arranged,State.set,overwritten,ok,diff] <;> grind
  have final := Link.stable (a:=mainEntry) (by decide +kernel) preserved
  have kept := (initial.chain middle).chain final
  refine ⟨b.back v (delivered c q mark),⟨callerWords,room,fullArea c mark,rfl,?_,
    rfl,rfl,fp,lr,zero,lrOk,kept.1,kept.2.1,fun bad => by contradiction⟩,rfl⟩
  rw [ops]
  change Goes _ _ _ _ (save ++ .branch true writer.symbol ::
    (setupOps reload clear ++ [.branch false mainEntry.symbol])) _ _ _
  refine .localOps (spill aligned) (.invoke (a:=writer) (List.Mem.tail _ (.head _)) aligned first back status ?_)
  refine .localOps (t:=b) (arrange line out k.2.1 available) ?_
  change Goes _ _ _ _ _ _ (s.r 30) _
  rw [← lr]
  exact .tail (a:=mainEntry) (.head _) (show (base+32)%16 = 0 by omega) next

#print axioms through
end Line.Edit.Joint
