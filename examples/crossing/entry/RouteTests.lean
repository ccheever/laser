-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import Routes
open ArmBlock

namespace ArmBlock.Route.Tests
def retWord := 0xd65f03c0
def mov := 0x52800009 -- mov w9,#0
def cmp := 0x710001bf -- cmp w13,#0
def sub := 0x5100056b -- sub w11,w11,#1
def subs := 0x7100056b
def cbz := 0x3400004b -- cbz w11,+8
def eq := 0x54000040 -- b.eq +8

-- A fresh Z can select a different successor. A register write between
-- subtraction and branch expires the correspondence even for an unrelated W.
example : check [sub,cbz,mov,retWord] [subs,eq,mov,retWord] = true := by decide +kernel
example : check [sub,mov,cbz,mov,retWord] [subs,mov,eq,mov,retWord] = false := by decide +kernel
example : check [sub,cbz,mov,retWord] [subs,cmp,eq,mov,retWord] = false := by decide +kernel
example : check [mov,retWord] [cmp,mov,retWord] = true := by decide +kernel
example : check [mov,eq,mov,retWord] [cmp,mov,eq,mov,retWord] = false := by decide +kernel

-- @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
-- A non-flag-setting SUB can carry different flags, but cannot
-- restore agreement for the conditional branch which follows it.
example : check [sub,retWord] [cmp,sub,retWord] = true := by decide +kernel
example : check [sub,eq,mov,retWord] [cmp,sub,eq,mov,retWord] = false := by decide +kernel

-- Pure target spins, missing successors, unsupported words, ADR and BR.
example : check [retWord] [cbz,retWord,0x14000000] = false := by decide +kernel
example : check [retWord] [cbz,retWord] = false := by decide +kernel
example : check [0] [0] = false := by decide +kernel
example : check [0x10000000,retWord] [0x10000000,retWord] = false := by decide +kernel
example : check [0xd61f0000] [0xd61f0000] = false := by decide +kernel
end ArmBlock.Route.Tests
