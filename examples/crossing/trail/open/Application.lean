-- @ref LLP 0049.017.011#checking-the-consumer-once
import Through
import Reject
import Quoted
namespace Sequence
open ArmBlock ArmBlock.Link Laser.Portable Trail Trail.Feed Trail.Feed.Charge
set_option maxHeartbeats 5000000
set_option maxRecDepth 8192

-- A bank for up to 1024 input words and 1024 editable words.
-- The three result cells are outside both slices and the private frame.
def bank : Area := fun p => p%4 = 0 ∧ 4096 ≤ p ∧ p+4 ≤ 12304

structure Provider where
  binding : Binding
  readerOK : @Fare.Verified binding
  sites : @Sites binding
  path : @Selection binding
  feed : binding.writer.source = {Quoted.feed with name := binding.writer.source.name}
  fare : binding.reader.source = Quoted.fare
  room : Separated binding.caller binding.entries 16384 16400 bank
  text : 16400 ≤ binding.writer.origin ∧ 16400 ≤ binding.reader.origin

-- The expected trace can distinguish writes that leave no visible
-- difference in the final prefix, including repeated writes to a slot.
structure Batch where
  input : List Nat
  consumed : Nat
  live : Nat
  edits : Writes
  price : Nat

def loadInput (m : Memory) (xs : List Nat) : Memory := fun p =>
  if 4096 ≤ p ∧ p < 8192 ∧ p%4 = 0 then xs[(p-4096)/4]? else m p

def start (n cap len : Nat) : State :=
  ⟨fun i => [4096,len+4294967296,8192,cap+4294967296,n+4294967296,12288][i]?.getD 32768,
   fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩

def published (m : Memory) (b : Batch) :=
  (Wide.publish ⟨0,applyWrites (loadInput m b.input) b.edits,12288⟩ (pack b.consumed b.live)).read

def finish (m : Memory) (b : Batch) := update (published m b) 12296 b.price

def fee (cap live i : Nat) := [8192,cap,live,12296][i]?.getD 777

def source (m : Memory) (cap n : Nat) (b : Batch) : Bool :=
  let s := start n cap b.input.length
  decide (b.input.length ≤ 1024 ∧ b.live ≤ cap ∧
    run (loadInput m b.input) (12*(b.input.length+1)+3)
      (initial s.r Quoted.feed.params 0) Quoted.feed.body =
      prependWrites b.edits (.value (pack b.consumed b.live)) ∧
    run (published m b) (3*b.live+5) (initial (fee cap b.live) Quoted.fare.params 0) Quoted.fare.body =
      .value b.price)

def accepted (m : Memory) (cap n : Nat) : List Batch → Bool
  | [] => true
  | b::rest => source m cap n b && accepted (finish m b) cap b.live rest

def owns (m : Memory) (cap n : Nat) :=
  (∀ p x, m p = some x → bank p) ∧ m 12288 = some n ∧ Ready cap n m 8192

def linked (p : Provider) (m : Memory) (cap n : Nat) (b : Batch) (u : Cpu) : Prop :=
  letI := p.binding
  let e : Env := ⟨p.binding.writer.origin,loadInput m b.input,12288⟩
  let front : Cpu := ⟨start n cap b.input.length,e.read,16400,none⟩
  let c := p.binding.caller
  Recorded c p.binding.entries 16384 bank front u [b.edits,[]] ∧
  (∃ a k, Link.enter 16384 c.origin c.ops front = some a ∧
    @agrees p.binding p.path.chosen.exits e a.regs k b.edits (pack b.consumed b.live)) ∧
  u.mem = finish m b ∧ u.mem 12292 = some b.consumed ∧ u.mem 12296 = some b.price ∧
  owns u.mem cap b.live

-- Replacing the input discards its old cells. It cannot initialize
-- a missing prefix cell, even when the new batch is empty.
theorem load {m cap n xs} (prior : owns m cap n) (size : List.length xs ≤ 1024) :
    (∀ p x, loadInput m xs p = some x → bank p) ∧
    accessible ⟨4096,xs.length,8192,cap⟩ (loadInput m xs) n := by
  obtain ⟨area,_,small,ok,ready⟩ := prior
  refine ⟨?_,⟨by dsimp; omega,Nat.le_refl _,?_⟩,small,ok,?_⟩
  · intro p x found
    unfold loadInput at found
    split at found
    · unfold bank; omega
    · exact area p x found
  · intro j hj
    change j < xs.length at hj
    change ∃ x, loadInput m xs (4096+4*j) = some x
    refine ⟨xs[j],?_⟩
    rw [loadInput,ite_eq_left (by omega),show (4096+4*j-4096)/4 = j by omega]
    exact List.getElem?_eq_getElem hj
  · intro j hj
    change ∃ x, loadInput m xs (8192+4*j) = some x
    rw [show loadInput m xs (8192+4*j) = m (8192+4*j) by rw [loadInput,ite_eq_right (by omega)]]
    exact ready j hj

-- Normalize only the reader's arguments before applying the portable
-- semantics. The lemma is parametric in the body and memory.
theorem charge {cap j : Nat} {regs : Nat → Nat} (size : cap ≤ 1024) (live : j ≤ cap)
    (base : regs 0 = 8192) (width : word (regs 1) = cap) (count : word (regs 2) = j) :
    initial regs [.view 0,.scalar 1] 0 = initial (fee cap j) [.view 0,.scalar 1] 0 := by
  have c : word (fee cap j 1) = cap := Nat.mod_eq_of_lt (show cap < 4294967296 by omega)
  have l : word (fee cap j 2) = j := Nat.mod_eq_of_lt (show j < 4294967296 by omega)
  simp only [initial,Nat.reduceAdd,base,width,count,c,l]; rfl

-- For any admissible batch the linked call produces a trace accepted
-- by the independent portable program. No expected result is an input.
theorem step (p : Provider) {m cap n} (input : List Nat) (own : owns m cap n)
    (capacity : cap ≤ 1024) (size : input.length ≤ 1024) :
    ∃ b u, b.input = input ∧ linked p m cap n b u ∧ source m cap n b = true := by
  letI := p.binding
  letI := p.readerOK
  letI := p.sites
  letI := p.path
  obtain ⟨data,mem⟩ := load own size
  let a : Views := ⟨4096,input.length,8192,cap⟩
  let e : Env := ⟨writer.origin,loadInput m input,12288⟩
  let s := start n cap input.length
  have len : W (input.length+4294967296) = input.length := by unfold W; omega
  have width : W (cap+4294967296) = cap := by unfold W; omega
  have used : W (s.r 4) = n := by
    have := own.2.2.2.1
    change W (n+4294967296) = n
    unfold W; omega
  have entry : Feed.args a e s := ⟨rfl,rfl,rfl,len,rfl,width⟩
  have text (x k : Nat) (fits : x+k ≤ 16400) : offCode x k :=
    ⟨.inl (Nat.le_trans fits p.text.1),.inl (Nat.le_trans fits p.text.2)⟩
  have slot : Slot e := ⟨rfl,show 12288%8 = 0 by decide,show 12288+8 ≤ _ by decide,text 12288 8 (by decide)⟩
  have loan : Loans a e := by
    have sourceArea : 4096+4*input.length ≤ 8192 := by omega
    have bufArea : 8192+4*cap ≤ 12288 := by omega
    exact ⟨⟨by change input.length ≤ _; omega,fun _ => ⟨show 4096%4 = 0 by decide,by change 4096+4*input.length ≤ _; omega⟩,
      fun _ => ⟨show 8192%4 = 0 by decide,by change 8192+4*cap ≤ _; omega⟩,.inr (.inr (.inl sourceArea))⟩,
      fun _ => .inl (Nat.le_trans sourceArea (show 8192 ≤ 12288 by decide)),
      fun _ => .inl bufArea,fun _ => text 8192 (4*cap) (by omega)⟩
  have feeSlot : ConsumerSlot a e (e.output+8) := by
    refine ⟨?_,?_,text 12296 4 (by decide),?_,?_,?_⟩
    all_goals simp only [a,e] <;> omega
  have buf : ∀ p, a.ptr ≤ p → p%4 = 0 → p+4 ≤ a.ptr+4*a.cap → bank p := by
    simp only [a,bank]; omega
  have room : Separated caller linkedEntries 16384 16400 bank := p.room
  have out : bank 12288 ∧ bank 12292 ∧ bank 12296 := by unfold bank; decide
  obtain ⟨i,j,k,w,xs,v,r,t,limit,cost,entered,arg,count,small,both,_,readerArgs,paid,_,exec,
    last,saved,_,again,area⟩ :=
    through entry used (show ReturnLink s by exact ⟨show 32768%4 = 0 by decide,show 32768 < _ by decide⟩)
      (show 16384%16 = 0 by decide) (show 8192 < _ by decide)
      (show 12288+16 ≤ _ by decide) slot loan feeSlot mem room data buf out
  have same : initial v.regs.r writer.source.params 0 =
      initial s.r Quoted.feed.params 0 := by
    have params : writer.source.params = [.view 0,.edit 1,.scalar 2] :=
      congrArg Definition.params p.feed
    rw [params]
    obtain ⟨_,_,src,num,dest,l⟩ := arg
    change word (v.regs.r 1) = _ at num
    change word (v.regs.r 3) = _ at l
    change word (v.regs.r 4) = _ at count
    change word (s.r 4) = _ at used
    have num' : word (s.r 1) = a.len := len
    have l' : word (s.r 3) = a.cap := width
    change _ = initial s.r [.view 0,.edit 1,.scalar 2] 0
    simp only [initial,Nat.reduceAdd,src,num,dest,l,count,num',l',used]
    rfl
  have body := congrArg Definition.body p.feed
  change writer.source.body = Quoted.feed.body at body
  let b : Batch := ⟨input,i,j,w,Fare.total xs j⟩
  refine ⟨b,t,rfl,⟨exec,⟨v,k,entered,both⟩,last,?_,?_,area,again.1,again.2.1⟩,?_⟩
  · rw [last]; exact saved.2.2.1
  · rw [last]; exact saved.1
  have bound : k ≤ 12*(input.length+1)+3 := cost
  have writes := both.2.2.2.2.2.1 (12*(input.length+1)+3-k)
  rw [same,body,Nat.add_sub_of_le bound] at writes
  obtain ⟨_,ptr,capR,delivered,_⟩ := readerArgs
  change i ≤ input.length at limit
  change j ≤ cap at small
  have countCell : (publishedEnv e w i j (e.output+8)).read e.output = some j :=
    (Trail.published (Edit.replay e w) i j (by omega) (by omega)).1
  have billed := Option.some.inj (delivered.symm.trans countCell)
  have fare : reader.source = Quoted.fare := p.fare
  have params : Quoted.fare.params = [.view 0,.scalar 1] := rfl
  have arguments := charge (regs:=r.regs.r) capacity small ptr capR billed
  rw [fare,params,arguments] at paid
  have publication : (publishedEnv e w i j (e.output+8)).read = published m b := rfl
  rw [publication] at paid
  unfold source
  dsimp only
  apply decide_eq_true
  exact ⟨size,small,writes,paid⟩

-- A portable trace fixes the edit order, both halves of the receipt,
-- and the price. It is independent of every provider choice.
theorem unique {m cap n} {x y : Batch} (small : cap ≤ 1024) (same : x.input = y.input)
    (left : source m cap n x = true) (right : source m cap n y = true) : x = y := by
  rcases x with ⟨xs,i,j,w,u⟩
  rcases y with ⟨ys,k,l,v,z⟩
  change xs = ys at same
  subst ys
  unfold source at left right
  dsimp only at left right
  obtain ⟨_,le,w1,p1⟩ := of_decide_eq_true left
  obtain ⟨_,lt,w2,p2⟩ := of_decide_eq_true right
  obtain ⟨rfl,packed⟩ := Tests.identifies (w1.symm.trans w2)
  unfold pack at packed
  have first : i = k := by omega
  have second : j = l := by omega
  subst i j
  unfold published at p1 p2
  dsimp only at p1 p2
  obtain rfl := Outcome.value.inj (p1.symm.trans p2)
  rfl

-- Thread the actual returned memory into the next visit. The
-- replacement of the input is explicit in loadInput. No host code
-- for choosing a provider or preparing input is being certified.
def History (m : Memory) (cap n : Nat) : List Provider → List Batch → Prop
  | [], [] => True
  | p::ps, b::bs => ∃ u, linked p m cap n b u ∧ History u.mem cap b.live ps bs
  | _, _ => False

theorem replay {m cap n} (capacity : cap ≤ 1024) (own : owns m cap n)
    (ps : List Provider) (bs : List Batch) (len : ps.length = bs.length)
    (ok : accepted m cap n bs = true) : History m cap n ps bs := by
  induction ps generalizing m n bs with
  | nil => cases bs <;> simp_all [History]
  | cons p ps ih =>
    cases bs with
    | nil => simp at len
    | cons b bs =>
      rw [accepted,Bool.and_eq_true] at ok
      obtain ⟨head,tail⟩ := ok
      have size : b.input.length ≤ 1024 := by
        unfold source at head
        exact (of_decide_eq_true head).1
      obtain ⟨x,u,input,exec,witness⟩ := step p b.input own capacity size
      obtain rfl := unique capacity input witness head
      rw [History]
      refine ⟨u,exec,ih exec.2.2.2.2.2 bs (by simpa using len) ?_⟩
      rw [exec.2.2.1]
      exact tail

-- No oracle of expected outputs or successful runs is required.
theorem produce {m cap n} (capacity : cap ≤ 1024) (own : owns m cap n)
    (ps : List Provider) (inputs : List (List Nat)) (len : ps.length = inputs.length)
    (bounded : ∀ xs ∈ inputs, xs.length ≤ 1024) :
    ∃ bs, bs.map Batch.input = inputs ∧ accepted m cap n bs = true ∧ History m cap n ps bs := by
  induction ps generalizing inputs m n with
  | nil =>
    cases inputs with
    | nil => exact ⟨[],rfl,rfl,trivial⟩
    | cons => simp at len
  | cons p ps ih =>
    cases inputs with
    | nil => simp at len
    | cons xs rest =>
      obtain ⟨b,u,same,exec,valid⟩ := step p xs own capacity (bounded xs (.head _))
      obtain ⟨bs,eq,ok,hist⟩ := ih exec.2.2.2.2.2 rest (by simpa using len)
        (fun ys h => bounded ys (.tail _ h))
      rw [exec.2.2.1] at ok
      exact ⟨b::bs,by simp [same,eq],by rw [accepted,valid,ok]; rfl,⟨u,exec,hist⟩⟩

#print axioms produce
#print axioms step
#print axioms unique
#print axioms replay
end Sequence
