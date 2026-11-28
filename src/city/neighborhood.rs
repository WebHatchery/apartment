//! Districts: type, statistics, reputation and available lots.

use macroquad_toolkit::data_loader::parse_json_labeled;
use macroquad_toolkit::rng;
use serde::{Deserialize, Serialize};

use std::collections::HashMap;

/// The type of neighborhood - each has distinct characteristics affecting gameplay
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum NeighborhoodType {
    /// High rent, high turnover, noisy, good for professionals
    Downtown,
    /// Families, stability, lower margins, quiet
    Suburbs,
    /// Students, artists, gentrification pressure, affordable
    Industrial,
    /// Elderly, regulations, preservation requirements, historic charm
    Historic,
}

impl NeighborhoodType {
    pub fn name(&self) -> &'static str {
        match self {
            NeighborhoodType::Downtown => "Downtown",
            NeighborhoodType::Suburbs => "Suburbs",
            NeighborhoodType::Industrial => "Industrial District",
            NeighborhoodType::Historic => "Historic Quarter",
        }
    }

    pub(super) fn key(&self) -> &'static str {
        match self {
            Self::Downtown => "Downtown",
            Self::Suburbs => "Suburbs",
            Self::Industrial => "Industrial",
            Self::Historic => "Historic",
        }
    }

    /// Color for UI display
    pub fn color(&self) -> macroquad::color::Color {
        use macroquad::color::Color;
        match self {
            NeighborhoodType::Downtown => Color::from_rgba(100, 149, 237, 255),
            NeighborhoodType::Suburbs => Color::from_rgba(144, 238, 144, 255),
            NeighborhoodType::Industrial => Color::from_rgba(255, 165, 79, 255),
            NeighborhoodType::Historic => Color::from_rgba(221, 160, 221, 255),
        }
    }
}

/// Dynamic stats for a neighborhood that change over time
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NeighborhoodStats {
    /// Crime level (0-100, higher = worse)
    pub crime_level: i32,
    /// Transit access score (0-100)
    pub transit_access: i32,
    /// Walkability score (0-100)
    pub walkability: i32,
    /// School quality (0-100) - matters for families
    pub school_quality: i32,
    /// Local services (shops, cafes, etc.) (0-100)
    pub services: i32,
    /// Current rent demand (affects application rate)
    pub rent_demand: f32,
    /// Gentrification pressure (0-100)
    pub gentrification: i32,
}

impl NeighborhoodStats {
    pub fn for_type(neighborhood_type: &NeighborhoodType) -> Self {
        let config = load_neighborhood_config().expect("neighborhood catalogue must be valid");
        config[neighborhood_type.key()].clone()
    }

    /// Apply monthly changes to neighborhood (gentrification, crime changes, etc.)
    pub fn tick(
        &mut self,
        neighborhood_type: &NeighborhoodType,
        effects: &crate::data::config::TurnEffectsConfig,
    ) {
        // Gentrification slowly increases in industrial areas
        if matches!(neighborhood_type, NeighborhoodType::Industrial)
            && self.gentrification < 100
            && rng::gen_range(0, 100) < 10
        {
            self.gentrification = (self.gentrification + 1).min(100);
            // Gentrification increases rent demand but pushes out long-term residents
            self.rent_demand = effects.clamp_rent_demand(self.rent_demand + 0.01);
        }

        // Crime fluctuates slightly
        let crime_change = rng::gen_range(-2, 3);
        self.crime_level = (self.crime_level + crime_change).clamp(5, 95);

        // Rent demand fluctuates
        let demand_change = rng::gen_range(-5, 6) as f32 / 100.0;
        self.rent_demand = effects.clamp_rent_demand(self.rent_demand + demand_change);
    }
}

/// A neighborhood in the city containing multiple building slots
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Neighborhood {
    pub id: u32,
    pub neighborhood_type: NeighborhoodType,
    pub name: String,
    pub stats: NeighborhoodStats,
    /// IDs of buildings in this neighborhood (player-owned)
    pub building_ids: Vec<u32>,
    /// Number of available property slots
    pub available_slots: u32,
    /// Player's reputation in this neighborhood (0-100)
    pub reputation: i32,
}

impl Neighborhood {
    pub fn new(id: u32, neighborhood_type: NeighborhoodType, name: &str) -> Self {
        let stats = NeighborhoodStats::for_type(&neighborhood_type);
        Self::with_stats(id, neighborhood_type, name, stats)
    }

    pub(super) fn with_stats(
        id: u32,
        neighborhood_type: NeighborhoodType,
        name: &str,
        stats: NeighborhoodStats,
    ) -> Self {
        Self {
            id,
            neighborhood_type,
            name: name.to_string(),
            stats,
            building_ids: Vec::new(),
            available_slots: 3, // Can acquire up to 3 buildings per neighborhood
            reputation: 50,
        }
    }

    /// Add a building to this neighborhood
    pub fn add_building(&mut self, building_id: u32) {
        if !self.building_ids.contains(&building_id) {
            self.building_ids.push(building_id);
        }
    }

    /// Check if we can add more buildings
    pub fn can_add_building(&self) -> bool {
        (self.building_ids.len() as u32) < self.available_slots
    }

    /// Historic quarters carry preservation regulations (stricter inspections).
    pub fn is_historic(&self) -> bool {
        matches!(self.neighborhood_type, NeighborhoodType::Historic)
    }

    /// Apply monthly tick
    pub fn tick(&mut self, effects: &crate::data::config::TurnEffectsConfig) {
        self.stats.tick(&self.neighborhood_type, effects);
    }
}

pub(super) fn load_neighborhood_config() -> Result<HashMap<String, NeighborhoodStats>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    const SOURCE: &str = "assets/neighborhoods.json";
    const EMBEDDED: &str = macroquad_toolkit::include_json_str!("../../assets/neighborhoods.json");
    #[cfg(not(target_arch = "wasm32"))]
    let json = match std::fs::read_to_string(SOURCE) {
        Ok(json) => json,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => EMBEDDED.to_owned(),
        Err(error) => return Err(format!("Could not read {SOURCE}: {error}")),
    };
    #[cfg(target_arch = "wasm32")]
    let json = EMBEDDED.to_owned();
    parse_neighborhood_config(&json)
}

fn parse_neighborhood_config(json: &str) -> Result<HashMap<String, NeighborhoodStats>, String> {
    const SOURCE: &str = "assets/neighborhoods.json";
    let config: HashMap<String, NeighborhoodStats> = parse_json_labeled(SOURCE, json)?;
    for kind in [
        NeighborhoodType::Downtown,
        NeighborhoodType::Suburbs,
        NeighborhoodType::Industrial,
        NeighborhoodType::Historic,
    ] {
        let stats = config
            .get(kind.key())
            .ok_or_else(|| format!("{SOURCE}: missing {}", kind.key()))?;
        if [
            stats.crime_level,
            stats.transit_access,
            stats.walkability,
            stats.school_quality,
            stats.services,
            stats.gentrification,
        ]
        .iter()
        .any(|value| !(0..=100).contains(value))
            || !stats.rent_demand.is_finite()
            || stats.rent_demand <= 0.0
        {
            return Err(format!("{SOURCE}: invalid statistics for {}", kind.key()));
        }
    }
    Ok(config)
}

#[cfg(test)]
mod tests;
