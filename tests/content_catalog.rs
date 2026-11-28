//! Authored catalogues must load with the references and identities play needs.

use apartment::data::templates::load_templates_result;
use apartment::narrative::{load_events_config, load_relationship_config, AchievementSystem};
use std::collections::HashSet;

#[test]
fn campaign_roster_is_a_contiguous_unlock_chain() {
    let templates = load_templates_result()
        .expect("campaign catalogue should load")
        .templates;
    assert!(templates.len() >= 6, "expected the full campaign roster");
    let mut orders: Vec<u32> = templates.iter().map(|item| item.unlock_order).collect();
    orders.sort_unstable();
    for (index, order) in orders.iter().enumerate() {
        assert_eq!(*order, index as u32, "unlock_order chain is not contiguous");
    }
    assert!(templates.iter().all(|item| item.neighborhood_id <= 3));
}

#[test]
fn tenant_requests_load_for_every_archetype() {
    let config = load_events_config();
    for archetype in ["Student", "Professional", "Artist", "Family", "Elderly"] {
        let requests = config
            .requests
            .get(archetype)
            .unwrap_or_else(|| panic!("no requests for {archetype}"));
        assert!(
            requests.len() >= 4,
            "{archetype} has too few request templates"
        );
    }
}

#[test]
fn relationship_events_load_all_categories() {
    let config = load_relationship_config();
    assert!(config.hostile.len() >= 8);
    assert!(config.friendly.len() >= 7);
    assert!(config.romance.len() >= 3);
    assert!(config.dilemma.len() >= 3);
}

#[test]
fn achievement_ids_are_unique() {
    let system = AchievementSystem::new();
    assert!(system.list.len() >= 20, "loaded {}", system.list.len());
    let ids: HashSet<_> = system
        .list
        .iter()
        .map(|achievement| &achievement.id)
        .collect();
    assert_eq!(ids.len(), system.list.len(), "duplicate achievement ids");
}
