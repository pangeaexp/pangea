//! El guardián de la vida: el papel del jugador en el planeta «La Tierra hace 500 millones de
//! años». No crea ni mueve vida, ni cambia el clima a voluntad: tiene una reserva de energía que
//! se recarga sola y la usa para reforzar, en un lugar, un mecanismo natural que ya existe allí.
//!
//! - Arrecife: en un mar cálido y lleno de vida. Fertiliza el mar de alrededor, retira CO₂ en
//!   carbonatos y, en una extinción, la vida de la zona resiste mejor.
//! - Turbera: en tierra húmeda con plantas. Entierra parte de la biomasa como carbono (así se
//!   formó el carbón del Carbonífero): las plantas vuelven a crecer tomando CO₂ y soltando oxígeno.
//! - Bosque: en un bosque. Forma suelo alrededor y, en una extinción, sirve de refugio.
//!
//! Cada zona reforzada dura 300 ciclos. Los datos van en `Planet::guardian`, el último campo del
//! planeta, con valor por defecto, así que las partidas guardadas antes siguen cargando.

use super::*;

/// Energía máxima del guardián.
pub const ENERGIA_MAX: f32 = 100.0;
/// Energía con la que empieza una partida (también una partida antigua que no la tenía).
pub const ENERGIA_INICIAL: f32 = 50.0;
/// Energía que se recarga en cada ciclo.
pub const ENERGIA_POR_CICLO: f32 = 0.1;
/// Radio de una zona reforzada, en casillas.
pub const RADIO_REFUGIO: i32 = 2;
/// Ciclos que dura una zona reforzada (15 millones de años fuera del Antropoceno).
pub const CICLOS_REFUGIO: u64 = 300;
/// Zonas reforzadas a la vez como máximo.
pub const MAX_REFUGIOS: usize = 5;
/// Parte del golpe de una extinción que llega a una casilla de un arrecife o un bosque reforzado.
pub const GOLPE_EN_REFUGIO: f32 = 0.5;
/// Fertilidad que ganan por ciclo las casillas de un arrecife o un bosque reforzado.
const FERTILIDAD_POR_CICLO: f32 = 1.0;
/// Parte de la biomasa que una turbera entierra en cada ciclo.
const ENTIERRO_TURBERA: f32 = 0.02;
/// Carbono [Mt] que un arrecife retira del aire en carbonatos por casilla de mar y ciclo.
const CARBONATO_ARRECIFE: f32 = 20.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[derive(strum::EnumIter, strum::AsRefStr)]
#[strum(serialize_all = "kebab-case")]
pub enum AccionGuardian {
    Arrecife,
    Turbera,
    #[default]
    Bosque,
}

impl AccionGuardian {
    pub fn coste(self) -> f32 {
        match self {
            AccionGuardian::Arrecife => 30.0,
            AccionGuardian::Turbera => 40.0,
            AccionGuardian::Bosque => 30.0,
        }
    }

    /// true si el mecanismo existe en la casilla: solo se refuerza lo que la naturaleza ha hecho.
    pub fn existe_en(self, tile: &Tile) -> bool {
        match self {
            AccionGuardian::Arrecife => {
                tile.biome.is_sea() && tile.fertility >= 20.0 && tile.sea_temp >= 291.15
            }
            AccionGuardian::Turbera => {
                tile.biome.is_land() && tile.biomass >= 4.0 && tile.rainfall >= 1000.0
            }
            AccionGuardian::Bosque => matches!(
                tile.biome,
                Biome::BorealForest | Biome::TemperateForest | Biome::TropicalRainforest
            ),
        }
    }

    /// Protege la zona en una extinción.
    pub fn refugio(self) -> bool {
        !matches!(self, AccionGuardian::Turbera)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Refugio {
    pub p: Coords,
    /// Ciclo en el que deja de actuar
    pub hasta: u64,
    /// Mecanismo reforzado (las partidas del primer guardián no lo tenían)
    #[serde(default)]
    pub tipo: AccionGuardian,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Guardian {
    pub energia: f32,
    pub refugios: Vec<Refugio>,
}

impl Default for Guardian {
    fn default() -> Self {
        Self {
            energia: ENERGIA_INICIAL,
            refugios: Vec::new(),
        }
    }
}

/// true si el jugador hace de guardián en este planeta (solo en La Tierra).
pub fn activo(planet: &Planet) -> bool {
    planet.basics.origin == super::deriva::PLANETA_TIERRA
}

/// Recarga la energía, aplica las zonas reforzadas y retira las que han caducado.
pub fn advance(planet: &mut Planet) {
    if !activo(planet) {
        return;
    }
    let cycles = planet.cycles;
    planet.corredores.retain(|c| c.hasta > cycles);
    let g = &mut planet.guardian;
    g.energia = (g.energia + ENERGIA_POR_CICLO).min(ENERGIA_MAX);
    g.refugios.retain(|r| r.hasta > cycles);

    let zonas = planet.guardian.refugios.clone();
    let densidad_masa = planet_densidad_masa(planet);
    let mut carbonato = 0.0;
    for r in zonas {
        for p in casillas_de(planet, r.p) {
            let tile = &mut planet.map[p];
            match r.tipo {
                AccionGuardian::Arrecife if tile.biome.is_sea() => {
                    tile.fertility += FERTILIDAD_POR_CICLO;
                    carbonato += CARBONATO_ARRECIFE;
                }
                AccionGuardian::Bosque if tile.biome.is_land() => {
                    tile.fertility += FERTILIDAD_POR_CICLO;
                }
                AccionGuardian::Turbera if tile.biome.is_land() => {
                    // La biomasa enterrada guarda su carbono; la que vuelve a crecer lo toma
                    // del aire y suelta oxígeno (biome::sim_biome).
                    let enterrada = tile.biomass * ENTIERRO_TURBERA;
                    tile.biomass -= enterrada;
                    tile.buried_carbon += enterrada * densidad_masa;
                }
                _ => (),
            }
        }
    }
    if carbonato > 0.0 {
        let co2 = planet.atmo.mass(GasKind::CarbonDioxide);
        let quitar = (carbonato * super::atmo::CO2_CARBON_WEIGHT_RATIO).min(co2 * 0.01);
        planet.atmo.set_mass(GasKind::CarbonDioxide, co2 - quitar);
    }
}

/// Masa de biomasa por unidad de densidad en una casilla (como Sim::biomass_density_to_mass).
fn planet_densidad_masa(planet: &Planet) -> f32 {
    let (w, h) = planet.map.size();
    let area = 4.0 * std::f32::consts::PI * planet.basics.radius * planet.basics.radius
        / (w as f32 * h as f32);
    area * 1e-9
}

/// Casillas de una zona reforzada con centro en `c`.
fn casillas_de(planet: &Planet, c: Coords) -> Vec<Coords> {
    let mut v = Vec::new();
    for dy in -RADIO_REFUGIO..=RADIO_REFUGIO {
        for dx in -RADIO_REFUGIO..=RADIO_REFUGIO {
            if let Some(p) = convertir_ciclico(planet, c + Coords::new(dx, dy)) {
                v.push(p);
            }
        }
    }
    v
}

/// Casillas dentro de alguna zona reforzada.
pub fn casillas_protegidas(planet: &Planet) -> Array2d<bool> {
    let (w, h) = planet.map.size();
    let mut protegidas = Array2d::new(w, h, false);
    for r in &planet.guardian.refugios {
        for p in casillas_de(planet, r.p) {
            protegidas[p] = true;
        }
    }
    protegidas
}

/// Parte del golpe de una extinción que llega a cada casilla (1 fuera de los refugios).
pub fn golpe_por_casilla(planet: &Planet) -> Array2d<f32> {
    let (w, h) = planet.map.size();
    let mut golpe = Array2d::new(w, h, 1.0);
    for r in planet.guardian.refugios.iter().filter(|r| r.tipo.refugio()) {
        for p in casillas_de(planet, r.p) {
            golpe[p] = GOLPE_EN_REFUGIO;
        }
    }
    golpe
}

/// Protección que puede influir en el movimiento durante el aviso de la sexta extinción.
pub(super) fn proteccion_durante_aviso(planet: &Planet) -> Option<Array2d<f32>> {
    if !activo(planet)
        || !planet
            .guardian
            .refugios
            .iter()
            .any(|r| r.tipo.refugio() && r.hasta > planet.cycles)
    {
        return None;
    }
    let evento = super::geologia::extincion("sexta")?;
    let golpe = super::geologia::ciclo_de(evento.ma);
    let aviso = golpe.saturating_sub(super::geologia::CICLOS_AVISO_EXTINCION);
    (aviso..golpe)
        .contains(&planet.cycles)
        .then(|| golpe_por_casilla(planet))
}

/// Coordenadas dentro del mapa, dando la vuelta en horizontal.
fn convertir_ciclico(planet: &Planet, p: Coords) -> Option<Coords> {
    let (w, h) = planet.map.size();
    if p.1 < 0 || p.1 >= h as i32 {
        return None;
    }
    Some(Coords::new(p.0.rem_euclid(w as i32), p.1))
}

/// Por qué no se puede reforzar una casilla.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Impedimento {
    FaltaEnergia,
    DemasiadasZonas,
    SinMecanismo,
}

impl Planet {
    pub fn guardian_impedimento(
        &self,
        accion: AccionGuardian,
        p: Option<Coords>,
    ) -> Option<Impedimento> {
        if self.guardian.energia < accion.coste() {
            Some(Impedimento::FaltaEnergia)
        } else if self.guardian.refugios.len() >= MAX_REFUGIOS {
            Some(Impedimento::DemasiadasZonas)
        } else if p.is_some_and(|p| !accion.existe_en(&self.map[p])) {
            Some(Impedimento::SinMecanismo)
        } else {
            None
        }
    }

    /// Refuerza el mecanismo natural de la casilla `p`. Devuelve true si se ha hecho.
    pub fn guardian_actuar(
        &mut self,
        accion: AccionGuardian,
        p: Coords,
        _sim: &mut Sim,
        _params: &Params,
    ) -> bool {
        if !activo(self) || self.guardian_impedimento(accion, Some(p)).is_some() {
            return false;
        }
        self.guardian.refugios.retain(|r| r.p != p);
        self.guardian.refugios.push(Refugio {
            p,
            hasta: self.cycles + CICLOS_REFUGIO,
            tipo: accion,
        });
        self.guardian.energia -= accion.coste();
        true
    }
}
