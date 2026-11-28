use super::*;

#[test]
fn test_neighborhood_creation() {
    let neighborhood = Neighborhood::new(0, NeighborhoodType::Downtown, "Central District");
    assert_eq!(neighborhood.name, "Central District");
    assert!(neighborhood.can_add_building());
}

#[test]
fn test_neighborhood_stats() {
    let json = include_str!("../../../assets/neighborhoods.json");
    let mut value: serde_json::Value = serde_json::from_str(json).unwrap();
    assert!(parse_neighborhood_config(json).is_ok());
    value.as_object_mut().unwrap().remove("Historic");
    let error = parse_neighborhood_config(&value.to_string()).unwrap_err();
    assert!(error.contains("assets/neighborhoods.json") && error.contains("Historic"));
    let mut value: serde_json::Value = serde_json::from_str(json).unwrap();
    value["Downtown"]["crime_level"] = serde_json::json!(101);
    assert!(parse_neighborhood_config(&value.to_string())
        .unwrap_err()
        .contains("Downtown"));
    assert!(parse_neighborhood_config("{")
        .unwrap_err()
        .contains("assets/neighborhoods.json"));
}
