use particle_wasm::ParticleWasmEngine;

fn make_engine_with_wood() -> ParticleWasmEngine {
    let mut engine = ParticleWasmEngine::new();
    engine.register_particle("wood", "#8B6914", 600.0, 0.7, 0.1, 0.0, 0.4);
    engine
}

fn make_cube_engine() -> (ParticleWasmEngine, u32) {
    let mut engine = make_engine_with_wood();
    let id = engine
        .create_shape("wood", r#"{"Box":{"size":[1.0,1.0,1.0]}}"#, 16)
        .unwrap();
    let placements =
        format!(r#"[{{"shape_id":{},"position":[0,0,0],"rotation":[0,0,0]}}]"#, id);
    engine.compose("cube", &placements).unwrap();
    (engine, id)
}

#[test]
fn test_register_and_list_particles() {
    let engine = make_engine_with_wood();
    let list: Vec<String> = serde_json::from_str(&engine.list_particles()).unwrap();
    assert!(list.contains(&"wood".to_string()));
}

#[test]
fn test_create_shape() {
    let mut engine = make_engine_with_wood();
    let id = engine
        .create_shape("wood", r#"{"Box":{"size":[1.0,1.0,1.0]}}"#, 16)
        .unwrap();
    assert!(id > 0);
}

#[test]
fn test_compose_and_inspect() {
    let (engine, _) = make_cube_engine();
    let info = engine.inspect("cube").unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&info).unwrap();
    assert_eq!(parsed["name"], "cube");
}

#[test]
fn test_get_vertex_data() {
    let (engine, _) = make_cube_engine();
    let data = engine.get_vertex_data("cube").unwrap();
    // Box mesh: 24 vertices × 9 floats (xyz + normal + rgb)
    assert_eq!(data.len(), 24 * 9);
}

#[test]
fn test_get_index_data() {
    let (engine, _) = make_cube_engine();
    let indices = engine.get_index_data("cube").unwrap();
    // Box mesh: 12 triangles × 3 indices
    assert_eq!(indices.len(), 36);
}

#[test]
fn test_day_night_cycle() {
    let mut engine = ParticleWasmEngine::new();

    // Default start time is 0.25 (sunrise) — should be daytime.
    let state: serde_json::Value =
        serde_json::from_str(&engine.get_day_night_state()).unwrap();
    assert!(state["is_day"].as_bool().unwrap());

    // Midnight (0.0) — should be night.
    engine.set_time(0.0);
    let state: serde_json::Value =
        serde_json::from_str(&engine.get_day_night_state()).unwrap();
    assert!(!state["is_day"].as_bool().unwrap());
}

#[test]
fn test_visible_chunks() {
    let engine = ParticleWasmEngine::new();
    let chunks_json = engine.get_visible_chunks(0.0, 0.0);
    let chunks: Vec<[i32; 2]> = serde_json::from_str(&chunks_json).unwrap();
    assert!(!chunks.is_empty());
    assert!(chunks.contains(&[0, 0]));
}

#[test]
fn test_validate_artifact() {
    let mut engine = make_engine_with_wood();
    let id = engine
        .create_shape("wood", r#"{"Box":{"size":[1.0,1.0,1.0]}}"#, 16)
        .unwrap();
    // Position at y=0.5 so the bottom face sits on the ground (box spans -0.5..+0.5 in y).
    let placements =
        format!(r#"[{{"shape_id":{},"position":[0,0.5,0],"rotation":[0,0,0]}}]"#, id);
    engine.compose("cube", &placements).unwrap();

    let result: serde_json::Value =
        serde_json::from_str(&engine.validate("cube").unwrap()).unwrap();
    assert!(result["valid"].as_bool().unwrap());
}
