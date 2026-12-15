impl AgentManifest {
    /// Manifest as a JSON value.
    pub fn to_json(&self) -> Value {
        json_result(5, manifest(self))
    }
}
impl RouteEntry {
    /// Route as a JSON value.
    pub fn to_json(&self) -> Value {
        json_result(6, route(self))
    }
}
impl ShapeEntry {
    /// Shape as a JSON value.
    pub fn to_json(&self) -> Value {
        json_result(7, shape(self))
    }
}
impl ToolAnnotations {
    /// Annotations as a JSON value.
    pub fn to_json(&self) -> Value {
        json_result(8, annotations(self))
    }
}
impl ToolEntry {
    /// Tool as a JSON value.
    pub fn to_json(&self) -> Value {
        json_result(9, tool(self))
    }
}
