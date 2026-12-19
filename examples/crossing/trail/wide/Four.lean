-- @ref LLP 0049.017.011#carrying-state-through-blocks
-- Replaces the Paired section. The prefix rule, two-input semantics,
-- window, termination argument, scalar path and client proofs are shared.
set_option maxHeartbeats 7200000

def hot := (writer.location? "hot").get (by decide +kernel)
def pairPC := (writer.location? "pair").get (by decide +kernel)

def cached (a : Views) (e : Env) (n value : Nat) :=
  0 < n → ∃ z, e.read (a.ptr+4*(n-1)) = some z ∧ W z = value

def running (a : Views) (e : Env) (s : State) (n k : Nat) :=
  k = batch ∨ (k = hot ∧ cached a e n (W (s.r 15)))

theorem cold : running a e s n batch := .inl rfl

variable {top z r : Nat}

-- Push/pop preserves the old live top, including when an earlier
-- cancelled pair wrote the same vacant cell.
theorem cancelKeeps (h : cached a e n top) (x : Nat) :
    cached a (Edit.replay e [(a.ptr+4*n,x)]) n top := by
  intro pos
  obtain ⟨v,read,val⟩ := h pos
  have ne : 4*(n-1) ≠ 4*n := by omega
  exact ⟨v,by simp [Edit.replay,applyWrites,update,ne,read],val⟩

theorem lastPair (a : Views) (e : Env) (n x y : Nat) :
    cached a (Edit.replay e (Edit.pairW (a.ptr+4*n) x y)) (n+2) (W y) := by
  intro _
  have addr : a.ptr+4*(n+1) = a.ptr+4*n+4 := by omega
  exact ⟨W y,by simp [Edit.replay,Edit.pairW,applyWrites,update,addr],word32 y⟩

theorem missing (h : cached a e n top) (test : n = 0 ∨ top ≠ W x) :
    misses e.read a n x := by
  by_cases empty : n = 0
  · exact .inl empty
  have pos : 0 < n := by omega
  obtain ⟨v,read,val⟩ := h pos
  exact .inr ⟨pos,v,read,by rw [show word v = top from val]; exact test.resolve_left empty⟩

-- Reuse two independently checked pairs. The second pair must still
-- read its input in the memory produced by the first.
theorem secondRead (bound : Areas a) (positive : 0 < a.cap) (j : Nat) (hj : j < a.len)
    (edge : e.read (a.src+4*j) = some x) (inside : Wide.inside a.ptr a.cap w = true) :
    (Edit.replay e w).read (a.src+4*j) = some x := by
  change applyWrites e.read w _ = _
  have := bound.apart
  rw [confinement inside _ 0 (by omega)]
  exact edge

def Inputs (a : Views) (e : Env) (i x y z r : Nat) :=
  e.read (a.src+4*i) = some x ∧ e.read (a.src+4*(i+1)) = some y ∧
  e.read (a.src+4*(i+2)) = some z ∧ e.read (a.src+4*(i+3)) = some r

theorem appendFour (bound : Areas a) (more : i+4 ≤ a.len) (room : n+4 ≤ a.cap)
    (inputs : Inputs a e i x y z r)
    (first : Prefix a e u i n (i+2) (n+2) (Edit.pairW (a.ptr+4*n) x y))
    (different : W y ≠ W z) (last : W z ≠ W r) :
    Prefix a e u i n (i+4) (n+4)
      (Edit.pairW (a.ptr+4*n) x y ++ Edit.pairW (a.ptr+4*(n+2)) z r) := by
  obtain ⟨_,_,left,right⟩ := inputs
  obtain ⟨al,_⟩ := bound.buf (by omega)
  have inside : Wide.inside a.ptr a.cap (Edit.pairW (a.ptr+4*n) x y) = true := by
    simp [Wide.inside,Edit.pairW]; omega
  apply first.extend
  intro t ok mem
  have next := two bound mem ok more room
    (secondRead bound (by omega) _ (by omega) left inside)
    (secondRead bound (by omega) _ (by omega) right inside)
    (missing (lastPair a e n x y) (.inr different))
  rwa [ite_eq_right last] at next

theorem cancelFour (bound : Areas a) (more : i+4 ≤ a.len) (room : n+4 ≤ a.cap)
    (inputs : Inputs a e i x y z r)
    (first : Prefix a e u i n (i+2) n [(a.ptr+4*n,W x)])
    (h : cached a e n top) (test : n = 0 ∨ top ≠ W z) (last : W z = W r) :
    Prefix a e u i n (i+4) n [(a.ptr+4*n,W x),(a.ptr+4*n,W z)] := by
  obtain ⟨_,_,left,right⟩ := inputs
  obtain ⟨al,_⟩ := bound.buf (by omega)
  have inside : Wide.inside a.ptr a.cap [(a.ptr+4*n,W x)] = true := by
    simp [Wide.inside]; omega
  refine first.extend (v:=[(a.ptr+4*n,W z)]) ?_
  intro t ok mem
  have next := two bound mem ok more (by omega)
    (secondRead bound (by omega) _ (by omega) left inside)
    (secondRead bound (by omega) _ (by omega) right inside)
    (missing (cancelKeeps h (W x)) test)
  rwa [ite_eq_left last] at next

-- Only a pop invalidates the cache. The reload path also handles an
-- initially empty buffer and a one-past pointer that wraps to zero.
theorem reload (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (upto : s.r 11 = limit)
    {pc} (entry : running a e s n pc) :
    ∃ t, Edit.Runs writer.words e pc s [] hot t ∧ regs a e t i n ∧
      t.r 11 = limit ∧ cached a e n (W (t.r 15)) := by
  rcases entry with rfl | ⟨rfl,h⟩
  case inr => exact ⟨s,.same,ok,upto,h⟩
  suffices run : Reaches writer.words [hot] e batch s (fun exit t w =>
      exit = .cut hot ∧ w = [] ∧ regs a e t i n ∧ t.r 11 = limit ∧
        cached a e n (W (t.r 15))) by
    obtain ⟨_,t,_,_,ran,rfl,rfl,done⟩ := run
    exact ⟨t,ran,done⟩
  obtain ⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩ := ok
  have small := mem.2.1
  have valid := mem.2.2.1
  have cnt : W n = n := Nat.mod_eq_of_lt (by omega)
  linked_path
  conv in (occs := *) hot => cbv
  conv in batch => cbv
  by_cases zero : n = 0
  · run_path
    simp [regs,args,cached, *]
  obtain ⟨v,read⟩ := mem.2.2.2 (n-1) (by omega)
  obtain ⟨al,sz⟩ := bound.buf (by omega)
  have back : X (difference (X (a.ptr+4*n)) 4) = a.ptr+4*(n-1) := by
    unfold difference X; omega
  iterate 2 follow_op
  rw [readStep (p:=a.ptr+4*(n-1)) (x:=v) (e:=e) 15 9 (.minus 4)
    (by decide) (by rfl) (by decide) (by rfl) (by rw [prior]; simp [tip,back])
    (by omega) (by omega) read]
  simp only [Nat.reduceSub,Nat.reduceAdd]
  run_path
  simp [regs,args,cached, *]

-- Gather the next four words once. Both store schedules start from
-- this same cut, with a live cache and a first input that can append.
def loaded (a : Views) (e : Env) (i n limit : Nat) (t : State) :=
  regs a e t i n ∧ t.r 11 = limit ∧ t.r 10 = i+4 ∧ i+4 ≤ limit ∧
  cached a e n (W (t.r 15)) ∧
  ∃ x y z r, Inputs a e i x y z r ∧ misses e.read a n x ∧
    t.r 7 = W x ∧ t.r 8 = W y ∧ t.r 13 = W z ∧ t.r 14 = W r

def gathered (a : Views) (e : Env) (u : Locals) (i n limit : Nat) : Post
  | .ret _,_,_ => False
  | .cut k,t,w =>
    if k = pairPC then w = [] ∧ loaded a e i n limit t
    else NextGroup running a e u i n limit k t w

theorem gather (bound : Areas a) (ok : regs a e s i n) (mem : accessible a e.read n)
    (here : ready a u i n) (upto : s.r 11 = limit) (span : window a i n limit)
    (cache : cached a e n (W (s.r 15))) :
    Reaches writer.words [pairPC,batch,header] e hot s (gathered a e u i n limit) := by
  obtain ⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩ := ok
  obtain ⟨low,high,spare⟩ := span
  have small := mem.2.1
  have valid := mem.2.2.1
  have size := bound.len
  have plus : W (i+4) = i+4 := Nat.mod_eq_of_lt (by omega)
  have width : W limit = limit := Nat.mod_eq_of_lt (by omega)
  have cnt : W n = n := Nat.mod_eq_of_lt (by omega)
  have atBatch := Eq.refl batch
  conv at atBatch => rhs; cbv
  have atScalar := Eq.refl header
  conv at atScalar => rhs; cbv
  have atPair := Eq.refl pairPC
  conv at atPair => rhs; cbv
  linked_path
  conv in pairPC => cbv
  conv in batch => cbv
  conv in header => cbv
  conv in hot => cbv
  by_cases stop : i+4 > limit
  · run_path
    simp [gathered,NextGroup,regs,args, *]
  have fits : i+4 ≤ limit := by omega
  obtain ⟨x,hx⟩ := mem.1.2.2 i (by omega)
  obtain ⟨y,hy⟩ := mem.1.2.2 (i+1) (by omega)
  obtain ⟨z,hz⟩ := mem.1.2.2 (i+2) (by omega)
  obtain ⟨r,hr⟩ := mem.1.2.2 (i+3) (by omega)
  obtain ⟨al,sz⟩ := bound.src (by omega)
  have p0 : X (a.src+i*4) = a.src+4*i := by unfold X; omega
  have p1 : X (a.src+4*i) = a.src+4*i := Nat.mod_eq_of_lt (by omega)
  have p2 : X (a.src+4*i+8) = a.src+4*(i+2) := by unfold X; omega
  have next0 : a.src+4*i+4 = a.src+4*(i+1) := by omega
  have next2 : a.src+4*(i+2)+4 = a.src+4*(i+3) := by omega
  have aligned (k : Nat) : (a.src+4*k)%4 = 0 := by omega
  have sz0 : a.src+4*i < 18446744073709551616 := by omega
  have sz1 : a.src+4*(i+1) < 18446744073709551616 := by omega
  have sz2 : a.src+4*(i+2) < 18446744073709551616 := by omega
  have sz3 : a.src+4*(i+3) < 18446744073709551616 := by omega
  iterate 6 follow_op
  generalize post : gathered a e u i n limit = goal
  by_cases zero : n = 0
  case' pos =>
    have miss : misses e.read a n x := .inl zero
    follow_op
    clear zero
  case' neg =>
    have positive : 0 < n := by omega
    iterate 2 follow_op
    by_cases same : W (s.r 15) = W x
    · obtain ⟨v,read,val⟩ := cache positive
      have popped := pop here (by omega) positive size valid hx read (val.trans same)
      have trans := one bound mem (by omega) (i:=i) (w:=[]) popped (.inl rfl)
      have k4 : X 4 = 4 := rfl
      have k1 : X 1 = 1 := rfl
      have dec : W (difference n 1) = n-1 := by unfold difference W; omega
      have inc : W (i+1) = i+1 := Nat.mod_eq_of_lt (by omega)
      have back : X (difference (X (a.ptr+4*n)) 4) = X (a.ptr+4*(n-1)) := by
        unfold difference X; omega
      simp [wp,step,change,ordinary,ArmBlock.next,exec,↓decrease,Operand.get,
        State.set,clip,Option.join, *]
      subst goal
      simp [gathered,NextGroup,running, *]
      refine ⟨i+1,by omega,n-1,?_⟩
      exact ⟨⟨by omega,high,by omega⟩,by simp [regs,args,Edit.replay, *],trans⟩
    have miss := missing cache (x:=x) (.inr same)
    follow_op
  all_goals
    subst goal
    run_path
    simp [gathered,loaded,regs,args, *]
    exact ⟨x,y,z,r,⟨hx,hy,hz,hr⟩,miss,rfl,rfl,rfl,rfl⟩

def sent (a : Views) (e : Env) (u : Locals) (i n limit : Nat) : Post
  | .ret _,_,_ => False
  | .cut k,t,w => NextGroup running a e u i n limit k t w

theorem stores (bound : Areas a) (mem : accessible a e.read n)
    (here : ready a u i n) (span : window a i n limit)
    (pkt : loaded a e i n limit s) :
    Reaches writer.words [hot] e pairPC s (sent a e u i n limit) := by
  obtain ⟨⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩,upto,next,go,cache,
    x,y,z,r,inputs,miss,v0,v1,v2,v3⟩ := pkt
  obtain ⟨low,high,spare⟩ := span
  have small := mem.2.1
  have size := bound.len
  have more : i+4 ≤ a.len := by omega
  have room : n+4 ≤ a.cap := by omega
  obtain ⟨al,sz⟩ := bound.buf (by omega)
  have inc2 : W (i+2) = i+2 := Nat.mod_eq_of_lt (by omega)
  have inc4 : W (i+4) = i+4 := Nat.mod_eq_of_lt (by omega)
  have grow2 : W (n+2) = n+2 := Nat.mod_eq_of_lt (by omega)
  have grow4 : W (n+4) = n+4 := Nat.mod_eq_of_lt (by omega)
  have cnt : W n = n := Nat.mod_eq_of_lt (by omega)
  have tipAt : X (a.ptr+4*n) = a.ptr+4*n := Nat.mod_eq_of_lt (by omega)
  have half : X (a.ptr+4*(n+2)) = a.ptr+4*(n+2) := Nat.mod_eq_of_lt (by omega)
  have plus2 : a.ptr+4*n+8 = a.ptr+4*(n+2) := by omega
  have plus4 : a.ptr+4*n+16 = a.ptr+4*(n+4) := by omega
  have aligned (k : Nat) : (a.ptr+4*k)%4 = 0 := by omega
  have few : a.ptr+4*n+4 ≤ 18446744073709551616 := by omega
  have safe : a.ptr+4*(n+2) ≤ 18446744073709551616 := by omega
  have safe' : a.ptr+4*(n+2)+8 ≤ 18446744073709551616 := by omega
  have atHot := Eq.refl hot
  conv at atHot => rhs; cbv
  have first := two bound mem here (by omega) (by omega) inputs.1 inputs.2.1 miss
  linked_path
  conv in hot => cbv
  conv in pairPC => cbv
  by_cases same : W x = W y
  · rw [ite_eq_left same] at first
    have kept := cancelKeeps cache (W x)
    by_cases both : W z = W r ∧ (n = 0 ∨ W (s.r 15) ≠ W z)
    · obtain ⟨equal,test⟩ := both
      have history := cancelFour bound more room inputs first cache test equal
      have still := cancelKeeps kept (W z)
      rw [same,equal] at history still
      by_cases zero : n = 0
      case' pos =>
        have eqZero := eq_true zero
        clear zero
        run_path
      case' neg =>
        have miss' := test.resolve_left zero
        rw [equal] at miss'
        run_path
      all_goals
        simp only [sent,NextGroup]
        refine .inr ⟨?_,i+4,n,by omega,⟨go,high,by omega⟩,?_,history,.inr ⟨atHot.symm,?_⟩⟩
        · simp [upto]
        · simp [regs,args,Edit.replay, *]
        · exact still
    · rw [same] at first kept
      by_cases equal : W z = W r
      case' pos =>
        have nonempty : n ≠ 0 := fun h => both ⟨equal,.inl h⟩
        have hit : W (s.r 15) = W r := by
          rw [← equal]; exact Classical.byContradiction fun h => both ⟨equal,.inr h⟩
        run_path
      case' neg => run_path
      all_goals
        simp only [sent,NextGroup]
        refine .inr ⟨?_,i+2,n,by omega,⟨by omega,high,by omega⟩,?_,first,.inr ⟨atHot.symm,?_⟩⟩
        · simp [upto]
        · simp [regs,args,Edit.replay, *]
        · exact kept
  · rw [ite_eq_right same] at first
    by_cases all : W y ≠ W z ∧ W z ≠ W r
    · obtain ⟨different,last⟩ := all
      have history := appendFour bound more room inputs first different last
      have still := lastPair a (Edit.replay e (Edit.pairW (a.ptr+4*n) x y)) (n+2) z r
      run_path
      simp only [sent,NextGroup]
      refine .inr ⟨?_,i+4,n+4,by omega,⟨go,high,by omega⟩,?_,history,.inr ⟨atHot.symm,?_⟩⟩
      · simp [upto]
      · simp [regs,args,Edit.replay, *]
      · simp; exact still
    · have still := lastPair a e n x y
      by_cases equal : W y = W z
      case' pos =>
        unfold Edit.pairW at first still
        rw [equal] at first still same
        run_path
      case' neg =>
        have last : W z = W r := Classical.byContradiction fun h => all ⟨equal,h⟩
        rw [last] at equal
        run_path
      all_goals
        simp only [sent,NextGroup]
        refine .inr ⟨?_,i+2,n+2,by omega,⟨by omega,high,by omega⟩,?_,first,.inr ⟨atHot.symm,?_⟩⟩
        · simp [upto]
        · simp [regs,args,Edit.replay, *]
        · simp; exact still

theorem resumeGroup (bound : Areas a) (ok : regs a e s i n)
    (mem : accessible a e.read n) (here : ready a u i n)
    (upto : s.r 11 = limit) (span : window a i n limit) {pc}
    (entry : running a e s n pc) :
    ∃ k t w, Edit.Runs writer.words e pc s w k t ∧ NextGroup running a e u i n limit k t w := by
  obtain ⟨v,pre,state,kept,cache⟩ := reload bound ok mem upto entry
  obtain ⟨exit,t,w,_,read,step⟩ := gather bound state mem here kept span cache
  cases exit with
  | ret => contradiction
  | cut k =>
    simp only [gathered] at step
    split at step
    · rename_i atPair
      subst k
      obtain ⟨rfl,packet⟩ := step
      obtain ⟨last,q,edits,_,write,h⟩ := stores bound mem here span packet
      cases last with
      | ret => contradiction
      | cut dest => exact ⟨dest,q,edits,pre.thenRun (read.thenRun write),h⟩
    exact ⟨k,t,w,pre.thenRun read,step⟩
