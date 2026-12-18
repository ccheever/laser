-- @ref LLP 0049.017.010.001#revision-for-storage-identity
import Contract
import Changes
open Laser.Edit Laser.Edit.K.Product Quoted
namespace PCs
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

-- Executable regression checks. See Contract and Retry for theorems.
def bytes (xs : List (Fin 256)) : Bytes := fun i => xs[i]?.getD 0
def initial : Heap := fun _ => word 99
def dst : View := ⟨10,2⟩
def two : Views := fun i => if i = 0 then ⟨0,3⟩ else dst
def three (n : Nat) : Views
  | 0 => ⟨0,1⟩
  | 1 => ⟨1,3⟩
  | 2 => ⟨4,n⟩
  | _ => dst

def probe (f : Service) (xs : List (Fin 256)) (v : Views) := do
  let r ← f (bytes xs) v initial
  return (r.values, (r.heap 11).toNat, r.events)

def saved := [Event.returned 2,.read 11,.returned 1,.returned 0]
def delayed := [Event.read 11,.returned 2,.returned 1,.returned 0]

-- Both failing retries reach an unknown opcode at capacity. The first
-- writes identical bits, the second changes the observed word.
def same : List (Fin 256) := [1,0,0,1,0,0,1,255]
def diff : List (Fin 256) := [1,0,0,1,1,1,255]
#guard probe closed3 same (three 4) = some ([2],2,saved)
#guard probe Delayed.closed3 same (three 4) = some ([2],2,delayed)
#guard probe closed3 diff (three 3) = some ([2],1,saved)
#guard probe Delayed.closed3 diff (three 3) = some ([1],1,delayed)
#guard probe Wrong.closed3 same (three 4) =
    some ([0],2,[.returned 2,.read 10,.returned 1,.returned 0])

def writes (x : Nat) := [Event.wrote 11 (word x), .wrote 10 (word 0)]
#guard probe closed0 [0,0,1] two = some ([3,2,2,0,0],2,writes 2)
#guard probe Table.closed0 [0,0,1] two = some ([2,0,2,4,1],1,writes 1)
#guard probe closed2 [0,0,1] two = some ([2],2,writes 2)
#guard probe Store.closed2 [0,0,1] two = some ([2],0,writes 0)
#guard probe Stage.closed1 [42,3,0] two = some ([limit],3,[.returned 0])
#guard probe Dropped.closed1 [42,3,0] two = some ([42],3,[.read 10,.returned 0])
#guard probe Stage.closed1 [42,0,0] two = some ([42],0,[.read 10,.returned 0])
#guard probe Written.closed1 [42,0,0] two = some ([0],0,[.read 11,.returned 0])
def empty : Views := fun i => if i = 0 then ⟨0,0⟩ else dst
#guard probe Logic.closed0 [] empty = some ([1],99,[])
#guard probe Logic.closed1 [] empty = none

-- Final contents alone miss a wrong first store at the same address.
#guard probe Logic.closed2 [] empty = some ([0],99,[.wrote 10 (word 0),.wrote 10 (word 0)])
#guard probe Overwritten.closed2 [] empty = some ([0],99,[.wrote 10 (word 0),.wrote 10 (word 1)])
def wide : Views := fun i => if i = 0 then ⟨0,32⟩ else dst
#guard probe Logic.closed3 [] wide = some ([11],99,[])
end PCs
