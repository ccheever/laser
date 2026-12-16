import assert from "node:assert/strict";
import {readFileSync} from "node:fs";

const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("suite.wasm"));
const addr=w.memory.grow(1)*65536;
const limits={"fields":[["fields_pair",1],["fields_exposed",128],["fields_name",1]],"search_calls":[["cache_read",1],["cache_write",1],["cache_change",1]],"known":[["known_slot",4294967295]],"publication":[["impact_start",1]],"solver_tables":[["motion_append",1],["motion_pose",1],["motion_velocity",1]],"visitors":[["visit_triangle",4294967295],["visit_core",4294967295],["visit_corner",3],["visit_part",4294967295]],"feature_keys":[["key_start",1]],"workspace":[["step_set",1],["step_return",1],["frontier",1]],"events":[["event_impact",4294967295],["event_clamp",4294967295],["event_first",3],["event_offer",3]],"pack_store":[["pack_width",5],["shadow_width",5]],"batch_groups":[["batch_op",8],["batch_count",5],["batch_lane",4]],"kernel":[["kernel_create",3],["kernel_enter",3],["kernel_leave",1]],"discovery":[["discovery_start",1],["discovery_local",3]],"flights":[["plane",4],["flight_count",4],["flight_slot",1],["flight_i",1],["flight_j",1]],"worklists":[["work_snapshot",1],["neighbor",3]],"feedback":[["roll_spent",1],["send_keep",2],["send_words",8]],"links":[["child_next",1],["joint_slot",4294967295],["joint_store",4294967295]],"overlaps":[["overlap_find",1],["overlap_emit",2],["overlap_mark",2]],"mesh_view":[["bind",1],["root",1],["incident",1]],"ledger":[["map_row",4294967295],["map_insert",4294967295],["map_slot",1],["map_impulse",4294967295],["map_before",13],["map_after",13],["observed",1]],"regions":[["region_index",4294967295],["region_state",3]],"narrow":[["narrow_a",5],["narrow_b",5]],solver_rows:[["entry",2],["entry_append",2],["entry_find",1],["entry_tag",2],["entry_slot",1]],changed_paths:[["path_window",2],["path_start",1],["path_slot",1]],adjacent:[["owner",2],["order",1]],tree_hits:[["hit_id",2],["hit_pair",2]],shape_spans:[["shape_kind",3],["shape_length",1],["shape_append",3],["shape_count",1]],tree_nodes:[["node_extent",2],["node_store",1],["node_parent",1],["node_load",1]],sweeps:[["sweep_create",4],["sweep_append",4],["sweep_slot",1],["sweep_support",4]],slots:[["slot_create",2],["slot_store",2],["slot_reject",2],["slot_next",1]],solver_bodies:[["motion",3],["start",1],["rewrite",3],["row",1],["dynamic",1]],body:[["columns",32],["mode",3],["slot",1]],geometry:[["kind",5],["store",5],["move",1]],patch:[["append",5],["point",4],["point_count",5],["count",5],["degraded",2],["lower",2],["keys",4],["pick",5]],part:[["part",5],["index",5],["part_store",5],["select",5]],proxy:[["presence",2],["insert",2],["bound",1]],scratch:[["budget",536870912],["storage",536870912],["extent",20],["growth",536870912],["size",20]]};
for (const [name,limit] of limits[process.argv[2]]) {
    const fn=w["laser_p3_guard_"+name];
    assert.equal(fn(limit-1,addr),0,name+" last legal input");
    const result=new Uint32Array(w.memory.buffer,addr,1);
    result[0]=0xffffffff;
    assert.equal(fn(limit,addr),4,name+" requires refusal");
    assert.equal(result[0],0xffffffff,name+" no output on refusal");
}
if (process.argv[2] === "proxy") {
    for (const [bits, expected] of [[0x7fc00001,1], [0x7f800001,1], [0xffc00001,1],
                                    [0x7f800000,1], [0x7f7fffff,0], [0xbf800001,2]]) {
        assert.equal(w.laser_p3_material_bits(bits,addr),0);
        assert.equal(new Uint32Array(w.memory.buffer,addr,1)[0],expected,bits.toString(16));
    }
}
