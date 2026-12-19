-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import FeedRelation
import ReadStep
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192
variable {a : Views} {e : Env} {s : State} {i n : Nat} {u : Locals}

-- Expose the next fetched instruction before splitting on an
-- unresolved condition. Share the prefix of sibling paths.
macro "follow_op" : tactic => `(tactic| (
  rw [wp]
  simp [step,change,ordinary,ArmBlock.next,exec,Operand.get,State.low,State.set,
    State.flags,clip,Option.join,guard,-below,prior,indexed,Env.load, *]))

theorem iteration (bound : Areas a) (ok : regs a e s i n) (le : i ≤ a.len)
    (mem : accessible a e.read n) (here : ready a u i n) :
    Loop.Segment writer.words [header,publishPC] e header s (visit a e u i n) := by
  obtain ⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩ := ok
  obtain ⟨⟨limit,_,edges⟩,small,valid,cells⟩ := mem
  have cnt : W n = n := Nat.mod_eq_of_lt (by omega)
  have pos : W i = i := Nat.mod_eq_of_lt (by omega)
  have width : W a.cap = a.cap := Nat.mod_eq_of_lt (by omega)
  have hs (x y) : (compare32 x y).test .hs = decide (x ≥ y) := rfl
  -- The same scalar proof can follow an arbitrary checked prefix.
  have head := Eq.refl header
  conv at head => rhs; cbv
  have last := Eq.refl publishPC
  conv at last => rhs; cbv
  have mix : n ||| (i <<< 32) = pack i n := by
    rw [Nat.or_comm,Nat.shiftLeft_eq]; exact combine i n (by omega)
  have fit : X (pack i n) = pack i n := Nat.mod_eq_of_lt (by unfold pack; omega)
  refine ⟨13,?_⟩
  conv in decodeAll _ => cbv
  conv in (occs := *) header => cbv
  conv in publishPC => cbv
  by_cases more : i < a.len
  case neg =>
    have ge : i ≥ a.len := by omega
    have halt := exhausted (m:=e.read) here (by omega) limit small valid
    run_path
    simp [visit,head,last,out,halt]
  have lt : ¬ i ≥ a.len := by omega
  obtain ⟨x,edge⟩ := edges i more
  obtain ⟨aligned,extent⟩ := bound.src (by omega)
  have atEdge : X (a.src+i*4) = a.src+4*i := by
    rw [Nat.mul_comm i]; exact Nat.mod_eq_of_lt (by omega)
  have align : (a.src+4*i)%4 = 0 := by omega
  have safe : a.src+4*i < 18446744073709551616 := by omega
  have inc : W (i+1) = i+1 := Nat.mod_eq_of_lt (by omega)
  have room (free : n < a.cap) : X (a.ptr+4*n) = a.ptr+4*n ∧
      (a.ptr+4*n)%4 = 0 ∧ a.ptr+4*n+4 ≤ 18446744073709551616 ∧
      W (n+1) = n+1 ∧ a.ptr+4*n+4 = a.ptr+4*(n+1) := by
    obtain ⟨al,sz⟩ := bound.buf (by omega)
    unfold X W
    omega
  iterate 3 follow_op
  by_cases zero : n = 0
  · have miss : misses e.read a n x := .inl zero
    follow_op
    by_cases eq : n = a.cap
    · have stop := full here more limit eq small edge miss
      have z : a.cap = 0 := by omega
      clear eq
      subst zero
      have packed : X (i <<< 32) = pack i 0 := by simpa using (congrArg X mix).trans fit
      run_path
      simp [visit,head,last,out,stop]
    · have free : n < a.cap := by omega
      obtain ⟨tipAt,al,sz,inc',plus⟩ := room free
      have pushOne := push here more limit free small edge miss
      have nz : 0 ≠ a.cap := by omega
      subst zero
      simp at al sz tipAt pushOne
      change proceeds a e.read u [(a.ptr,W x)] (i+1) 1 at pushOne
      run_path
      simp [visit,regs,args,after,Edit.replay, *]
  have positive : 0 < n := by omega
  obtain ⟨y,top⟩ := cells (n-1) (by omega)
  obtain ⟨al,sz⟩ := bound.buf (by omega)
  have back : X (difference (X (a.ptr+4*n)) 4) = a.ptr+4*(n-1) := by
    unfold difference X; omega
  have topAlign : (a.ptr+4*(n-1))%4 = 0 := by omega
  have topSafe : a.ptr+4*(n-1) < 18446744073709551616 := by omega
  follow_op
  rw [readStep (p:=a.ptr+4*(n-1)) (x:=y) (e:=e) 8 9 (.minus 4)
    (by decide) (by rfl) (by decide) (by rfl) (by rw [prior]; simp [tip,back])
    topAlign topSafe top]
  simp only [Nat.reduceSub,Nat.reduceAdd]
  follow_op
  by_cases same : W y = W x
  · have popOne := pop here more positive limit valid edge top same
    have k4 : X 4 = 4 := rfl
    have k1 : X 1 = 1 := rfl
    have dec : W (difference n 1) = n-1 := by unfold difference W; omega
    have baseBefore : X (a.ptr+4*(n-1)) = a.ptr+4*(n-1) := Nat.mod_eq_of_lt topSafe
    simp [wp,step,change,ordinary,ArmBlock.next,exec,↓decrease,Operand.get,
      State.set,clip,Option.join, *]
    simp [visit,regs,args,after,Edit.replay, *]
  have miss : misses e.read a n x := .inr ⟨positive,y,top,same⟩
  iterate 2 follow_op
  by_cases eq : n = a.cap
  · have stop := full here more limit eq small edge miss
    have eql : (compare32 n a.cap).test .eq = true := by simp [eq]
    clear eq
    run_path
    simp [visit,head,last,out,stop]
  have free : n < a.cap := by omega
  obtain ⟨tipAt,al',sz',inc',plus⟩ := room free
  have pushOne := push here more limit free small edge miss
  change proceeds a e.read u [(a.ptr+4*n,W x)] (i+1) (n+1) at pushOne
  run_path
  simp [visit,regs,args,after,Edit.replay, *] <;> omega

#print axioms iteration
-- @ref LLP 0049.017.011#provider-substitution
theorem closed (bound : Areas a) : (process a).Closed writer.words := by
  rintro ⟨i,n,u⟩ e s h
  obtain ⟨regs,le,mem,locals⟩ := h
  refine ⟨by simp [process],_,iteration bound regs le mem locals,?_⟩
  exact fun _ _ _ step _ => advance bound (i:=i) (n:=n) (s:=s) (u:=u) (e:=e)
    ⟨regs,le,mem,locals⟩ step

section SingleWriter
theorem runWriter (bound : Areas a) {x : Mark} (start : (process a).live x e s) :
    Reaches writer.words [publishPC] e header s (final a e x) :=
  (process a).run (closed bound) start

end SingleWriter
#print axioms runWriter
end Trail.Feed
