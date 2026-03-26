use joshua;

#[test]
fn error_types_accessible() {
    let e = joshua::error::JoshuaError::InvalidParameter("test".into());
    assert!(e.to_string().contains("test"));
}

#[test]
fn simulation_config_defaults() {
    let cfg = joshua::simulation::SimulationConfig::new();
    assert_eq!(cfg.tick_rate_hz, 60);
    assert!(!cfg.headless);
}

#[test]
fn npc_id_roundtrip() {
    let id = joshua::npc::NpcId::new();
    let json = serde_json::to_string(&id).unwrap();
    let back: joshua::npc::NpcId = serde_json::from_str(&json).unwrap();
    assert_eq!(id, back);
}
