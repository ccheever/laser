-- @ref LLP 0049.017.011#provider-substitution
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

-- An append also establishes a second entry to the loop. That
-- entry may skip the memory read only while w7 names the top.
def hot := (writer.location? "cached").get (by decide +kernel)

def cached (a : Views) (m : Memory) (s : State) :=
  0 < s.r 4 ∧ m (a.ptr+4*(s.r 4-1)) = some (W (s.r 7))

def logical : Exit → Exit
  | .cut k => .cut (if k = hot then header else k)
  | .ret k => .ret k

def checkedVisit (a : Views) (e : Env) (u : Locals) (i n : Nat) : Post := fun exit t w =>
  visit a e u i n (logical exit) t w ∧ (exit = .cut hot → cached a (Edit.replay e w).read t)

theorem iteration (flag : Bool) (cache : flag = true → cached a e.read s)
    (bound : Areas a) (ok : regs a e s i n) (le : i ≤ a.len)
    (mem : accessible a e.read n) (here : ready a u i n) :
    Loop.Segment writer.words [header,hot,publishPC] e
      (if flag then hot else header) s (checkedVisit a e u i n) := by
  obtain ⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩ := ok
  obtain ⟨⟨limit,_,edges⟩,small,valid,cells⟩ := mem
  have cnt : W n = n := Nat.mod_eq_of_lt (by omega)
  have pos : W i = i := Nat.mod_eq_of_lt (by omega)
  have width : W a.cap = a.cap := Nat.mod_eq_of_lt (by omega)
  have hs (x y) : (compare32 x y).test .hs = decide (x ≥ y) := rfl
  have head : header = 7 := by decide +kernel
  have last : publishPC = 29 := by decide +kernel
  have hhot : hot = 19 := by decide +kernel
  have mix : n ||| (i <<< 32) = pack i n := by
    rw [Nat.or_comm,Nat.shiftLeft_eq]; exact combine i n (by omega)
  have fit : X (pack i n) = pack i n := Nat.mod_eq_of_lt (by unfold pack; omega)
  refine ⟨13,?_⟩
  conv in decodeAll _ => cbv
  conv in (occs := *) header => cbv
  conv in (occs := *) hot => cbv
  conv in publishPC => cbv
  by_cases more : i < a.len
  case neg =>
    have ge : i ≥ a.len := by omega
    have halt := exhausted (m:=e.read) here (by omega) limit small valid
    cases flag <;> run_path <;> simp [checkedVisit,logical,visit,head,hhot,last,out,halt]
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
  by_cases zero : n = 0
  · have cold : flag = false := by
      cases flag
      · rfl
      · have := (cache rfl).1; omega
    subst flag
    iterate 3 follow_op
    have miss : misses e.read a n x := .inl zero
    follow_op
    by_cases eq : n = a.cap
    · have stop := full here more limit eq small edge miss
      have z : a.cap = 0 := by omega
      clear eq
      subst zero
      have packed : X (i <<< 32) = pack i 0 := by simpa using (congrArg X mix).trans fit
      run_path
      simp [checkedVisit,logical,visit,head,hhot,last,out,stop]
    · have free : n < a.cap := by omega
      obtain ⟨tipAt,al,sz,inc',plus⟩ := room free
      have pushOne := push here more limit free small edge miss
      have nz : 0 ≠ a.cap := by omega
      subst zero
      simp at al sz tipAt pushOne
      change proceeds a e.read u [(a.ptr,W x)] (i+1) 1 at pushOne
      run_path
      simp [checkedVisit,logical,cached,visit,regs,args,after,Edit.replay,applyWrites,update, *]
  have positive : 0 < n := by omega
  obtain ⟨y,top⟩ := cells (n-1) (by omega)
  obtain ⟨al,sz⟩ := bound.buf (by omega)
  have back : X (difference (X (a.ptr+4*n)) 4) = a.ptr+4*(n-1) := by
    unfold difference X; omega
  have topAlign : (a.ptr+4*(n-1))%4 = 0 := by omega
  have topSafe : a.ptr+4*(n-1) < 18446744073709551616 := by omega
  cases flag
  case' false =>
    iterate 4 follow_op
    rw [readStep (p:=a.ptr+4*(n-1)) (x:=y) (e:=e) 8 9 (.minus 4)
      (by decide) (by rfl) (by decide) (by rfl) (by rw [prior]; simp [tip,back])
      topAlign topSafe top]
    simp only [show (10:Nat)-1=9 from rfl,show (11:Nat)+1=12 from rfl]
    follow_op
  case' true =>
    have sameTop : W (s.r 7) = y := by
      have h := (cache rfl).2
      rw [count,top] at h
      exact (Option.some.inj h).symm
    iterate 6 follow_op
  all_goals
    by_cases same : W y = W x
    · have popOne := pop here more positive limit valid edge top same
      have k4 : X 4 = 4 := rfl
      have k1 : X 1 = 1 := rfl
      have dec : W (difference n 1) = n-1 := by unfold difference W; omega
      have baseBefore : X (a.ptr+4*(n-1)) = a.ptr+4*(n-1) := Nat.mod_eq_of_lt topSafe
      simp [wp,step,change,ordinary,ArmBlock.next,exec,↓decrease,Operand.get,
        State.set,clip,Option.join, *]
      simp [checkedVisit,logical,cached,visit,regs,args,after,Edit.replay,applyWrites, *]
    have miss : misses e.read a n x := .inr ⟨positive,y,top,same⟩
    iterate 2 follow_op
    by_cases eq : n = a.cap
    · have stop := full here more limit eq small edge miss
      have eql : (compare32 n a.cap).test .eq = true := by simp [eq]
      clear eq
      run_path
      simp [checkedVisit,logical,visit,head,hhot,last,out,stop]
    have free : n < a.cap := by omega
    obtain ⟨tipAt,al',sz',inc',plus⟩ := room free
    have pushOne := push here more limit free small edge miss
    change proceeds a e.read u [(a.ptr+4*n,W x)] (i+1) (n+1) at pushOne
    run_path
    simp [checkedVisit,logical,cached,visit,regs,args,after,Edit.replay,applyWrites,update, *] <;> omega

#print axioms iteration
-- The old step theorem understands a single logical header. Map
-- both arrivals there, but retain the real PC and cache obligation
-- in the loop that runs the linked instructions.
def splitLoop (a : Views) : Loop (Bool × Mark) where
  headers := [header,hot]
  exits := [publishPC]
  pc := fun x => if x.1 then hot else header
  rank := fun x => (process a).rank x.2
  live := fun x e s => (process a).live x.2 e s ∧ (x.1 = true → cached a e.read s)
  goal := fun x => (process a).goal x.2

theorem closed (bound : Areas a) : (splitLoop a).Closed writer.words := by
  rintro ⟨flag,i,n,u⟩ e s ⟨ok,cache⟩
  refine ⟨by cases flag <;> simp [splitLoop],_,
    iteration flag cache bound ok.1 ok.2.1 ok.2.2.1 ok.2.2.2,?_⟩
  rintro exit t w ⟨post,top⟩ _
  have step := advance bound (i:=i) (n:=n) (s:=s) (u:=u) (e:=e) ok post
  cases exit with
  | ret => exact step
  | cut k =>
    by_cases warm : k = hot
    · subst k
      simp only [logical,Loop.nextGoal,process,List.mem_singleton,ite_true] at step
      obtain ⟨y,_,lt,state,suffix⟩ := step
      simp only [Loop.nextGoal,splitLoop,List.mem_cons,List.not_mem_nil,or_false,or_true,ite_true]
      exact ⟨(true,y),rfl,lt,⟨state,fun _ => top rfl⟩,suffix⟩
    simp only [logical,Loop.nextGoal,process,List.mem_singleton,ite_eq_right warm] at step
    simp only [Loop.nextGoal,splitLoop,List.mem_cons,List.not_mem_nil,warm,or_false]
    by_cases atHeader : k = header
    · subst k
      simp only [ite_true] at step ⊢
      obtain ⟨y,_,lt,state,suffix⟩ := step
      exact ⟨(false,y),rfl,lt,⟨state,by simp⟩,suffix⟩
    · simp only [ite_eq_right atHeader] at step ⊢
      exact step

theorem runWriter (bound : Areas a) {x : Mark} (start : (process a).live x e s) :
    Reaches writer.words [publishPC] e header s (final a e x) :=
  (splitLoop a).run (closed bound) (x:=(false,x)) (e:=e) (s:=s) ⟨start,by simp⟩

#print axioms runWriter
end Trail.Feed
