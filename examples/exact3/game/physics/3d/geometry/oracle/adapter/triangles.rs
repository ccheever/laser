impl TriMesh3D {
    pub(super) fn query_triangles(&self,g:&Geometry,at:Pose,request:Aabb,mut visit:impl FnMut([Point;3])){
        let basis=kg::p3_query_frame(&k_frame(g),&k_pose(at)).unwrap();
        let area=kg::P3Box{lo:kv(request.min),hi:kv(request.max)};
        let mut start=0;
        loop{
            let node=kg::p3_query_node(&basis,&self.store,&area,start).unwrap();
            if node==self.store[3]{return;}
            visit(std::array::from_fn(|j|rw(kg::p3_query_corner(&basis,&self.store,node,j as _).unwrap())));
            start=node+1;
        }
    }
}
