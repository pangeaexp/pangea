mod achivement;
mod action;
mod animal;
pub mod antropoceno;
mod atmo;
mod biome;
mod buildings;
mod civ;
mod civ_energy;
pub(crate) mod corredores;
mod decadence;
mod defs;
pub mod deriva;
pub mod edades;
mod especies;
mod event;
mod exodus;
#[cfg(feature = "futurica_lab")]
pub(crate) mod futurica;
pub mod geologia;
mod geological_event;
pub mod guardian;
mod heat_transfer;
mod initial_conditions;
mod map_generator;
#[cfg(feature = "guardian_demo")]
pub(crate) mod mapa_guardian;
pub mod marte;
mod misc;
#[cfg(feature = "guardian_demo")]
pub(crate) mod mision_antropoceno;
mod monitoring;
pub mod naturaleza;
mod new;
mod plague;
pub mod predicciones;
mod report;
mod requirement;
mod resources;
pub(crate) mod riesgo_antropoceno;
pub mod senales;
mod serde_with_types;
mod sim;
mod stat;
pub mod tendencia;
mod tile_event;
mod war;
mod water;

pub mod debug;

pub use self::achivement::{ACHIVEMENTS, Achivement, check_achivements};
pub use self::atmo::Atmosphere;
use self::civ::Civs;
pub use self::defs::*;
pub use self::event::*;
pub use self::report::*;
pub use self::requirement::Requirement;
pub use self::resources::*;
pub use self::sim::Sim;
pub use self::stat::{Record, Stat};
pub use self::tile_event::TileEvents;
pub use self::water::*;

use fnv::FnvHashMap;
use geom::{Array2d, Coords};
use misc::SymmetricalLinearDist;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use strum::IntoEnumIterator;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tile {
    pub biome: Biome,
    pub structure: Option<Structure>,
    pub animal: [Option<Animal>; AnimalSize::LEN],
    pub height: f32,
    /// Biomass density [kg/m2]
    pub biomass: f32,
    /// Tile fertility [%]
    pub fertility: f32,
    /// Air temperature [K]
    pub temp: f32,
    /// Sea temperature [K]
    pub sea_temp: f32,
    pub rainfall: f32,
    pub vapor: f32,
    /// Buried carbon mass [Mt]
    pub buried_carbon: f32,
    pub ice: f32,
    pub tile_events: TileEvents,
}

impl Default for Tile {
    fn default() -> Self {
        Self {
            biome: Biome::Rock,
            structure: None,
            animal: [None, None, None],
            height: 0.0,
            biomass: 0.0,
            fertility: 0.0,
            temp: 300.0,
            sea_temp: 300.0,
            rainfall: 0.0,
            vapor: 0.0,
            buried_carbon: 0.0,
            ice: 0.0,
            tile_events: TileEvents::default(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Building {
    pub n: u32,
    pub control: BuildingControlValue,
}

impl Building {
    fn enabled(&self) -> u32 {
        match self.control {
            BuildingControlValue::AlwaysEnabled => self.n,
            BuildingControlValue::IncreaseRate(_) => self.n,
        }
    }
}

#[derive(Clone, Copy, PartialEq, PartialOrd, Default, Debug, Serialize, Deserialize)]
pub enum BuildingControlValue {
    #[default]
    AlwaysEnabled,
    IncreaseRate(i32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Planet {
    pub cycles: u64,
    pub basics: Basics,
    pub state: State,
    pub res: Resources,
    pub map: Array2d<Tile>,
    pub atmo: Atmosphere,
    pub water: Water,
    pub space_buildings: FnvHashMap<SpaceBuildingKind, Building>,
    pub events: Events,
    pub civs: Civs,
    pub stat: Stat,
    pub reports: Reports,
    /// Pangea: energía y refugios del guardián. Va al final y con valor por defecto para que las
    /// partidas guardadas antes sigan cargando.
    #[serde(default)]
    pub guardian: guardian::Guardian,
    /// Pangea: linajes que siguen vivos sin especie visible en el mapa (ver `especies`). También
    /// al final y con valor por defecto.
    #[serde(default)]
    pub linajes_ocultos: Vec<especies::LinajeOculto>,
    /// false en las partidas guardadas antes de los linajes ocultos: al cargarlas se reponen los
    /// que debería haber en su fecha (ver `especies::reponer_linajes`).
    #[serde(default)]
    pub linajes_al_dia: bool,
    /// Versión del reloj geológico (0: partidas sin tramos en el Cuaternario; ver
    /// `geologia::migrar_reloj`).
    #[serde(default)]
    pub reloj: u8,
    /// Temperatura media de los últimos ciclos (ver `edades::clima_estable`). Se guarda con la
    /// partida para que cargarla no reinicie la cuenta de estabilidad del clima.
    #[serde(default)]
    pub temperaturas_recientes: std::collections::VecDeque<f32>,
    /// CO₂ de la civilización, sus sumideros y el calentamiento (ver `antropoceno`).
    #[serde(default)]
    pub carbono_humano: antropoceno::CarbonoHumano,
    /// Programa de Marte de la civilización (ver `marte`).
    #[serde(default)]
    pub marte: marte::Marte,
    /// Hitos de la civilización que se retrasan (ver `edades::vigilar`).
    #[serde(default)]
    pub hitos: edades::Hitos,
    /// Corredores temporales del Guardián. Los guardados anteriores no tienen esta lista.
    #[serde(default)]
    pub(crate) corredores: Vec<corredores::Corredor>,
    /// Proyecciones de tendencia guardadas en los capítulos (ver `tendencia`). También al final.
    #[serde(default)]
    pub proyecciones: Vec<tendencia::Proyeccion>,
    /// Predicciones del guardián (ver `predicciones`). También al final.
    #[serde(default)]
    pub predicciones: predicciones::Predicciones,
    /// Poblaciones de animales de los últimos registros de la Historia, ordenadas por id (ver
    /// `senales`). También al final.
    #[serde(default)]
    pub poblaciones: std::collections::VecDeque<Vec<(AnimalId, f32)>>,
    /// Señales lentas enseñadas en los últimos capítulos, para no repetirlas (ver `senales`).
    /// También al final.
    #[serde(default)]
    pub senales_vistas: Vec<senales::SenalVista>,
}

impl Planet {
    pub fn advance(&mut self, sim: &mut Sim, params: &Params) {
        self.update(sim, params);
        self.cycles += 1;
        self.res.apply_diff();
        let capitulos = sim.capitulos.len();
        if !sim.preparando {
            self::geologia::advance(self, sim, params);
            self::deriva::advance(self, sim, params);
            self::guardian::advance(self);
            self::naturaleza::advance(self, sim, params);
            self::especies::advance(self, sim, params);
        }

        self::atmo::sim_atmosphere(self, sim, params);
        self::civ_energy::update_civ_energy(self, sim, params);
        self::tile_event::advance(self, sim, params);
        self::buildings::advance(self, sim, params);
        self::heat_transfer::advance(self, sim, params);
        self::water::sim_water(self, sim, params);
        self::biome::sim_biome(self, sim, params);
        self::animal::sim_animal(self, sim, params);
        self::civ::sim_civs(self, sim, params);
        self::antropoceno::advance(self, params);
        self::marte::advance(self, sim);
        self::edades::vigilar(self, sim, params);
        self::event::advance(self, sim, params);
        self::stat::record_stats(self, params);
        self::senales::registrar(self, params);
        self::edades::registrar_temperatura(self);
        if !sim.preparando {
            // Primera Ley de la Futúrica: en cada capítulo nuevo se guarda lo que la tendencia
            // prevé, y al llegar su fecha se compara con lo que pasó.
            if let Some(capitulo) = sim.capitulos.get(capitulos..).and_then(|c| c.last()) {
                let capitulo = capitulo.clone();
                self::tendencia::guardar(self, params);
                self::predicciones::plantear(self, sim, params, &capitulo);
                self::senales::anotar_vistas(self, params);
            }
            self::tendencia::advance(self, params);
            self::predicciones::advance(self, params);
        }
    }

    /// Update after user action without advance the cycle
    pub fn update(&mut self, sim: &mut Sim, params: &Params) {
        // Variables need to initialize before simulation
        self.res.reset_before_update();
        self.state.solar_power_multiplier = 1.0;

        self::civ_energy::update_civ_domain(self, sim);
        self::buildings::update(self, sim, params);

        // Pangea: en La Tierra el Sol se vuelve más brillante con el tiempo.
        if guardian::activo(self) {
            self.state.solar_power_multiplier *= naturaleza::multiplicador_sol(self.cycles);
        }
        self.state.solar_power = self.basics.solar_constant * self.state.solar_power_multiplier;

        // Add gene point based on planet biomass
        self.res.diff_gene_point =
            (self.stat.sum_biomass / params.sim.coef_gene_point_income).sqrt();
    }

    pub fn n_tile(&self) -> u32 {
        let size = self.map.size();
        size.0 * size.1
    }

    pub fn calc_longitude_latitude<T: Into<Coords>>(&self, coords: T) -> (f32, f32) {
        let coords = coords.into();
        let (nx, ny) = self.map.size();

        let x = (2.0 * coords.0 as f32 + 1.0) / (2.0 * nx as f32); // 0.0 ~ 1.0
        let y = ((2.0 * coords.1 as f32 + 1.0) / (2.0 * ny as f32)) * 2.0 - 1.0; // -1.0 ~ 1.0

        let longtitude = x * 2.0 * PI; // 0.0 ~ 2pi
        let latitude = y.asin(); // -pi/2 ~ pi/2
        (longtitude, latitude)
    }

    pub fn height_above_sea_level(&self, p: Coords) -> f32 {
        self.map[p].height - self.water.sea_level
    }
}

pub fn start_planet_to_start_params(id: &str, params: &Params) -> StartParams {
    let mut rng = misc::get_rng();

    let start_planet = params
        .start_planets
        .iter()
        .find(|start_planet| start_planet.id == id)
        .unwrap();

    let mut atmo = params.default_start_params.atmo.clone();

    if let Some(range) = start_planet.nitrogen {
        *atmo.get_mut(&GasKind::Nitrogen).unwrap() =
            rng.sample(SymmetricalLinearDist::from(range)).into();
    }
    if let Some(range) = start_planet.oxygen {
        *atmo.get_mut(&GasKind::Oxygen).unwrap() =
            rng.sample(SymmetricalLinearDist::from(range)).into();
    }
    if let Some(range) = start_planet.carbon_dioxide {
        *atmo.get_mut(&GasKind::CarbonDioxide).unwrap() =
            rng.sample(SymmetricalLinearDist::from(range)).into();
    }
    if let Some(range) = start_planet.argon {
        *atmo.get_mut(&GasKind::Argon).unwrap() =
            rng.sample(SymmetricalLinearDist::from(range)).into();
    }

    StartParams {
        basics: Basics {
            name: "".into(),
            origin: id.into(),
            radius: floor(
                10.0,
                rng.sample(SymmetricalLinearDist::from(start_planet.radius)),
            ) * 1000.0,
            solar_constant: floor(
                10.0,
                rng.sample(SymmetricalLinearDist::from(start_planet.solar_constant)),
            ),
            geothermal_power: start_planet
                .geothermal_power
                .map(|geothermal_power| rng.sample(SymmetricalLinearDist::from(geothermal_power)))
                .unwrap_or(params.default_start_params.basics.geothermal_power),
        },
        difference_in_elevation: rng.sample(SymmetricalLinearDist::from(start_planet.elevation)),
        water_volume: rng.sample(SymmetricalLinearDist::from(start_planet.water_volume)),
        atmo,
        initial_conditions: start_planet.initial_conditions.clone(),
        height_table: start_planet.height_table.clone(),
        target_sea_level: start_planet.target_sea_level,
        target_sea_area: start_planet.target_sea_area,
        height_map: if id == deriva::PLANETA_TIERRA {
            let (w, h) = params.default_start_params.size;
            deriva::mapa_altura(geologia::MA_INICIO, w, h)
        } else {
            start_planet.height_map.clone()
        },
        initial_buried_carbon: start_planet.initial_buried_carbon.clone(),
        ..params.default_start_params.clone()
    }
}

fn floor(a: f32, f: f32) -> f32 {
    (f / a).floor() * a
}
