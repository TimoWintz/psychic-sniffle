//! The materials table: the physical properties of every block type.
//!
//! This is both the in-game handbook and the data the simulators read. Values are representative
//! room-temperature figures in SI units.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Material {
    Air = 0,
    Rock,
    Soil,
    Grass,
    Sand,
    Water,
    Steel,
    Copper,
    Timber,
    Concrete,
    /// Painted survey block: steel with a bright coating, used for markers and targets.
    Marker,
    /// Hull plating salvaged from the wreck.
    HullAlloy,
    /// Leaves and fronds of the island's plants.
    Foliage,
    /// Crystalline silica; the island's quartz glows faintly.
    Quartz,
    /// Dressed pale stone: the ancient road and its machines.
    Limestone,
    /// The same stone worn into a channel: the groove the builders' cart runs in.
    Groove,
    /// The builders' conductor: a near-black stone cut in bars. Its resistivity differs from save to save
    /// (see `first_light::Ch2Layout::rm`), so the table has none until the player has measured it.
    DarkStone,
}

#[derive(Clone, Copy, Debug)]
pub struct Properties {
    pub name: &'static str,
    /// kg/m^3
    pub density: f64,
    /// J/(kg K)
    pub specific_heat: f64,
    /// W/(m K)
    pub thermal_conductivity: f64,
    /// ohm m; `f64::INFINITY` for insulators, `f64::NAN` for one no table can give
    pub resistivity: f64,
    /// dimensionless refractive index at visible wavelengths; `None` for opaque materials
    pub refractive_index: Option<f64>,
    /// sRGB, 0 to 1.
    pub colour: [f32; 3],
    pub solid: bool,
}

impl Material {
    pub const ALL: [Material; 17] = [
        Material::Air,
        Material::Rock,
        Material::Soil,
        Material::Grass,
        Material::Sand,
        Material::Water,
        Material::Steel,
        Material::Copper,
        Material::Timber,
        Material::Concrete,
        Material::Marker,
        Material::HullAlloy,
        Material::Foliage,
        Material::Quartz,
        Material::Limestone,
        Material::Groove,
        Material::DarkStone,
    ];

    pub fn from_id(id: u8) -> Material {
        Material::ALL.get(id as usize).copied().unwrap_or(Material::Air)
    }

    pub fn id(self) -> u8 {
        self as u8
    }

    pub fn is_solid(self) -> bool {
        self.properties().solid
    }

    /// Mass of one block (1 m^3) in kilograms.
    pub fn block_mass(self) -> f64 {
        self.properties().density
    }

    pub fn properties(self) -> Properties {
        let p = |name, density, specific_heat, thermal_conductivity, resistivity, refractive_index, colour, solid| Properties {
            name,
            density,
            specific_heat,
            thermal_conductivity,
            resistivity,
            refractive_index,
            colour,
            solid,
        };
        const INSULATOR: f64 = f64::INFINITY;
        match self {
            Material::Air => p("Air", 1.2, 1005.0, 0.026, INSULATOR, Some(1.0003), [0.0, 0.0, 0.0], false),
            Material::Rock => p("Rock", 2700.0, 790.0, 2.9, INSULATOR, None, [0.46, 0.43, 0.54], true),
            Material::Soil => p("Soil", 1500.0, 800.0, 0.5, INSULATOR, None, [0.47, 0.38, 0.34], true),
            Material::Grass => p("Turf", 1300.0, 900.0, 0.4, INSULATOR, None, [0.27, 0.60, 0.50], true),
            Material::Sand => p("Sand", 1600.0, 830.0, 0.3, INSULATOR, None, [0.90, 0.77, 0.66], true),
            Material::Water => p("Water", 1000.0, 4186.0, 0.6, 2.0e5, Some(1.333), [0.10, 0.42, 0.52], false),
            Material::Steel => p("Steel", 7850.0, 490.0, 50.0, 1.4e-7, None, [0.42, 0.46, 0.52], true),
            Material::Copper => p("Copper", 8960.0, 385.0, 400.0, 1.7e-8, None, [0.72, 0.40, 0.20], true),
            Material::Timber => p("Timber", 600.0, 1700.0, 0.15, INSULATOR, None, [0.58, 0.40, 0.22], true),
            Material::Concrete => p("Concrete", 2400.0, 880.0, 1.4, INSULATOR, None, [0.70, 0.70, 0.68], true),
            Material::Marker => p("Survey marker", 7850.0, 490.0, 50.0, 1.4e-7, None, [0.98, 0.56, 0.08], true),
            Material::HullAlloy => p("Hull alloy", 4500.0, 520.0, 7.0, 1.7e-6, None, [0.62, 0.70, 0.80], true),
            Material::Foliage => p("Foliage", 650.0, 2500.0, 0.2, INSULATOR, None, [0.22, 0.55, 0.60], true),
            Material::Quartz => p("Quartz", 2650.0, 740.0, 7.7, INSULATOR, Some(1.544), [0.62, 0.96, 0.92], true),
            Material::Limestone => p("Limestone", 2600.0, 910.0, 2.2, INSULATOR, None, [0.86, 0.82, 0.72], true),
            Material::Groove => p("Worn limestone", 2600.0, 910.0, 2.2, INSULATOR, None, [0.52, 0.49, 0.43], true),
            Material::DarkStone => p("Dark stone", 2200.0, 720.0, 80.0, f64::NAN, None, [0.10, 0.10, 0.13], true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for m in Material::ALL {
            assert_eq!(Material::from_id(m.id()), m);
        }
        assert_eq!(Material::from_id(250), Material::Air);
    }

    #[test]
    fn only_air_and_water_are_passable() {
        for m in Material::ALL {
            assert_eq!(m.is_solid(), !matches!(m, Material::Air | Material::Water));
        }
    }

    #[test]
    fn only_dark_stone_has_to_be_measured() {
        for m in Material::ALL {
            assert_eq!(m.properties().resistivity.is_nan(), m == Material::DarkStone, "{m:?}");
        }
    }

    #[test]
    fn transparent_materials_have_valid_refractive_indices() {
        for m in Material::ALL {
            let n = m.properties().refractive_index;
            if matches!(m, Material::Air | Material::Water | Material::Quartz) {
                assert!(n.is_some_and(|v| v >= 1.0), "{m:?} has refractive index >= 1");
            } else {
                assert!(n.is_none(), "{m:?} is opaque");
            }
        }
    }
}
