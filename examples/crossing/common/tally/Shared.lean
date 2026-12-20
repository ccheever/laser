-- @ref LLP 0049.017.014#carrying-a-local-step
import WholePath

namespace LocalStep
open Route Lap Rows Regions


-- A byte request is an observation in Route, not a Lap cell load.
-- The peer observer conflates it with arrival at the next header.
-- Require separate evidence excluding every such instruction.
def noRequest (code : Code) : Bool :=
  code.all fun (pc,w) => match extended pc w with
    | some (.byte _ _) => false
    | _ => true

def NoByteRequest (code : Code) :=
  ∀ pc a b, (code.lookup pc).bind (extended pc) ≠ some (.byte a b)

theorem noByte {code : Code} (clean : noRequest code = true) : NoByteRequest code := by
  intro pc a b bad
  induction code with
  | nil => cases bad
  | cons pair rest ih =>
    obtain ⟨site,w⟩ := pair
    simp only [noRequest,List.all_cons,Bool.and_eq_true] at clean
    by_cases hit : pc = site
    · subst pc
      simp [List.lookup] at bad
      have h := clean.1
      rw [bad] at h
      contradiction
    · have different : (pc == site) = false := by simpa using hit
      simp [List.lookup,different] at bad
      exact ih clean.2 bad

def privateCells (r : Regs) (mem : Memory) : Layer where
  replace a := decide ((stack r).start ≤ a.toNat ∧ a.toNat + 4 ≤ (stack r).start + (stack r).bytes)
  values := mem

theorem combine (r : Regs) (m mem : Memory) :
    (privateCells r mem).apply m = join r m mem := by
  funext a
  simp [privateCells,Layer.apply,join,overlay]

theorem inPacket {g r m q a} (sp : Layout r) (valid : ¬low (r 1) < low (r 2))
    (given : Slot.Transport (Chain.entry g r) m q) (h : Within (q 2) (low (q 3)) a) :
    (packet r).has a := by
  have base : q 2 = r 0 + low (r 2)*4 := by
    rw [given.split.suffix]
    change r 0 + low (low (r 2))*4 = _
    rw [Calls.low_low]
  have len : (low (q 3)).toNat = (low (r 1)).toNat - (low (r 2)).toNat := by
    rw [given.split.limit]
    change (low (low (low (r 1)-r 2))).toNat = _
    rw [Calls.low_low,Slot.sub (rfl : low (low (r 1)) = low (low (r 1))) (Calls.low_low (r 2)).symm]
    rw [Batch.low_nat,BitVec.toNat_sub_of_le (Nat.le_of_not_lt valid)]
    have cap : (low (r 1)).toNat < 4294967296 := by rw [Batch.low_nat];omega
    omega
  have limit := sp.data
  rw [BitVec.lt_def] at valid
  have start : (q 2).toNat = (r 0).toNat + (low (r 2)).toNat*4 := by
    have mul : (low (r 2)*4).toNat = (low (r 2)).toNat*4 :=
      BitVec.toNat_mul_of_lt (by change (low (r 2)).toNat*4 < 2^64;omega)
    rw [base,BitVec.toNat_add_of_lt (by rw [mul];omega),mul]
  unfold Within at h
  simp only [Range.has,packet]
  omega

theorem fits {g r m q} (sp : Layout r) (valid : ¬low (r 1) < low (r 2))
    (given : Slot.Transport (Chain.entry g r) m q) (mem : Memory) :
    Away (privateCells r mem) q := by
  have no (a : Word) (h : (packet r).has a) : (privateCells r mem).replace a = false :=
    decide_eq_false (fun inside => exclude sp.localData inside h)
  have count : low (q 1) = low (r 2) := given.split.size.trans (Calls.low_low _)
  have key : q 0 = r 0 := given.split.ptr
  have limit := sp.data
  rw [BitVec.lt_def] at valid
  constructor
  · intro a h
    apply no
    rw [key,count] at h
    unfold Within at h
    simp only [Range.has,packet]
    omega
  · exact fun a h => no a (inPacket sp valid given h)

theorem placed {step : Step} (again : Replay step)
    (rule : ∀ r m, step r m = some (law r m)) {q s m final}
    (off : Away s q) (loop : Chain.Matches step q m final) :
    Chain.Matches step q (s.apply m) (s.apply final) := by
  intro o args
  have copy : Away s o := by
    constructor
    · rw [args.base,args.size];exact off.keys
    · rw [args.dest,args.limit];exact off.bins
  have start : Away s (change o 10 0) := ⟨copy.keys,copy.bins⟩
  have step := scalar (step:=step) again rule (loop o args).1 start
  exact ⟨step,Lap.returns rule step⟩

-- Internal stores commute with the overlay when both cells belong
-- to the frame. The payload is arbitrary, including a saved pointer.
theorem internal {s : Range} {a : Word} (inside : s.has a) (localMem m : Memory) (v : Word) :
    put (overlay s localMem m) a v = overlay s (put localMem a v) m := by
  funext x
  by_cases h : x = a
  · subst x
    unfold Range.has at inside
    rw [read_back,overlay,ite_eq_left inside,read_back]
  · simp [put,overlay,h]

theorem double {r a} (fit : Wrapper.InFrame r a) (mem m : Memory) (v : Word) :
    Slot.put64 (join r m mem) a v = join r m (Slot.put64 mem a v) := by
  have cap := (r 31).isLt
  unfold Wrapper.InFrame at fit
  have next : (a+4).toNat = a.toNat + 4 :=
    BitVec.toNat_add_of_lt (by change a.toNat + 4 < 2^64;omega)
  have left : (stack r).has a := by simp only [Range.has,stack];omega
  have right : (stack r).has (a+4) := by simp only [Range.has,stack,next];omega
  rw [Slot.put64,join,internal left,internal right]
  rfl

theorem onStack {r q : Regs} (layout : Layout r) (sp : q 31 = Wrapper.base r)
    (mem m : Memory) :
    Stack.spill q (join r m mem) = join r m (Stack.spill q mem) ∧
    Stack.after q (join r m mem) = join r m (Stack.after q mem) := by
  have inside := (Wrapper.enough layout.frame).2.2
  have first := inside (Stack.down (Wrapper.base r)) (by simp)
  have second := inside (Stack.down (Wrapper.base r)+8) (by simp)
  have third := inside (Wrapper.base r+8) (by simp)
  have pair : Stack.spill q (join r m mem) = join r m (Stack.spill q mem) := by
    simp only [Stack.spill,sp,double first,double second]
  refine ⟨pair,?_⟩
  simp only [Stack.after,pair,sp,show Wrapper.base r+8+0 = Wrapper.base r+8 by simp,double third]

-- Continue from the exact registers and memory returned by each
-- preceding visit, including the public pointer carried in x19.
def Returned (g : Chain.Program) (r t : Regs) (pc : Nat) (final saved : Memory) :=
  ∃ x y u z,
    Stack.visit g.update pc 4 [] t (join r final saved) = some x ∧
    x.stop = .back (BitVec.ofNat 64 (g.caller.pc 32)) ∧
    Stack.visit g.caller 32 2 [15,34] x.r x.mem = some y ∧
    y.stop = .atPC (g.caller.pc 34) ∧
    Stack.visit g.caller 34 2 [36] y.r y.mem = some u ∧
    u.stop = .atPC (g.caller.pc 36) ∧ u.log = [.write (r 3) 0] ∧
    Stack.visit g.caller 36 5 [] u.r u.mem = some z ∧ z.stop = .back (r 30) ∧
    z.r 0 = 0 ∧ z.r 19 = r 19 ∧ z.r 20 = r 20 ∧ z.r 21 = r 21 ∧ z.r 22 = r 22 ∧
    z.r 29 = r 29 ∧ z.r 30 = r 30 ∧ z.r 31 = r 31 ∧
    z.mem = Slot.put64 y.mem (r 3) 0 ∧ Slot.load64 z.mem (r 3) = 0 ∧
    ∀ a, (packet r).has a → z.mem a = final a

theorem complete {g : Chain.Program} {r q t : Regs} {pc final mem}
    (layout : Layout r) (sp : q 31 = Wrapper.base r) (dest : q 19 = r 3)
    (closed : Stack.Closed g.update g.caller q (join r final mem) t pc)
    (report : Regions.Return g.caller r final (Stack.after q mem) 0) :
    Returned g r t pc final (Stack.spill q mem) := by
  obtain ⟨before,after⟩ := onStack layout sp mem final
  obtain ⟨x,y,pop,link,_,_,_,_,_,memory,again,arrived,_,same,zero,address,base⟩ := closed
  rw [before] at pop
  obtain ⟨u,z,store,rest⟩ := report y.r zero (address.trans dest) (base.trans sp)
  have synced := same.trans (memory.trans after)
  rw [←synced] at store rest
  exact ⟨x,y,u,z,pop,link,again,arrived,store,rest⟩

-- The updater can run with the caller and callee frame present.
-- The scalar peer is a comparison from the same initial state,
-- never an invocation from the K executable.
def Shared (g : Chain.Program) (r q : Regs) (m mem : Memory) :=
  let saved := Stack.spill q mem
  Stack.visit g.update 0 1 [1] q (join r m mem) =
    some (Stack.openFrame g.update q (join r m mem)) ∧
  Stack.spill q (join r m mem) = join r m saved ∧
  ∃ t final pc, Flow.Full g.update g.setup g.tail (Stack.pushed q) m t final pc ∧
    Flow.Path g.update g.setup g.tail (Stack.pushed q) (join r m saved) t (join r final saved) pc ∧
    Chain.Matches g.other q (join r m saved) (join r final saved) ∧
    Stack.spill q (join r final mem) = join r final saved ∧
    Stack.Closed g.update g.caller q (join r final mem) t pc ∧
    Stack.after q (join r final mem) = join r final (Stack.after q mem) ∧
    Returned g r t pc final saved

theorem share {p : Mapped.Images} (bound : Mapped.Bound p)
    {r q m mem} (sp : Layout r) (valid : ¬low (r 1) < low (r 2))
    (stack : q 31 = Wrapper.base r) (ptr : q 6 = q 31+8) (dest : q 19 = r 3)
    (link : q 30 = BitVec.ofNat 64 (p.caller.pc 32))
    (given : Slot.Transport (Chain.entry (Mapped.program p) r) m q)
    (run : Chain.Complete (Mapped.program p) r q m mem) :
    Shared (Mapped.program p) r q m mem := by
  obtain ⟨t,final,pc,full,_,ret,_,_,loop⟩ := run
  let saved := Stack.spill q mem
  have away := fits sp valid given saved
  have pushed : Away (privateCells r saved) (Stack.pushed q) := ⟨away.keys,away.bins⟩
  have k := total bound pushed full.1
  have o := placed (step:=(Mapped.program p).other) (peer p) bound.run.other away loop
  rw [combine,combine] at k o
  have exit : pc = 11 ∨ pc = 100 := by cases full.1 <;> decide
  have closed := Stack.closed bound.run.inner link ptr full.2.1 exit (join r final mem)
  have sync := onStack sp stack mem final
  exact ⟨bound.run.inner.push _ _,(onStack sp stack mem m).1,t,final,pc,
    full,k,o,sync.1,closed,sync.2,complete (g:=Mapped.program p) sp stack dest closed (ret sp)⟩

-- Discharge the physical premises from the actual call. The pending
-- arm remains explicit and supplies no result at all.
def AtCall (g : Chain.Program) (r : Regs) (m mem : Memory) (v : Nat → Lanes.Values) :=
  ∃ t q out, Producer.Accepted g.site (Chain.entry g r) m v t ∧
    Slot.Delivered g.port (Chain.entry g r) t q (Wrapper.base r) (Chain.stack r mem) out ∧
    Slot.Transport (Chain.entry g r) m q ∧
    ((Chain.Narrow r m ∧ Flow.Open g.update (Stack.pushed q) m) ∨ Shared g r q m out.stack)

theorem client {p : Mapped.Images} (bound : Mapped.Bound p) (r : Regs) (m mem : Memory)
    (v : Nat → Lanes.Values) (sp : Layout r) (valid : ¬low (r 1) < low (r 2)) :
    Chain.Rejected (Mapped.program p) r m mem v ∨ AtCall (Mapped.program p) r m mem v := by
  have whole := Mapped.replay bound r m mem v sp.frame sp.data
  obtain ⟨_,_,_,_,_,_,outcome⟩ := whole
  rw [ite_eq_right valid] at outcome
  rcases outcome with error|⟨t,q,out,hit,sent,given,_,rest⟩
  · exact .inl error
  refine .inr ⟨t,q,out,hit,sent,given,?_⟩
  rcases rest with narrow|done
  · exact .inl narrow
  obtain ⟨_,_,_,_,_,stack,ptr,dest,link,_⟩ := sent
  rw [stack.symm] at ptr
  rw [bound.run.link] at link
  exact .inr (share bound sp valid stack ptr dest link given done)

end LocalStep
