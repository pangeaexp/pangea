//! Edades de la civilización humana de La Tierra con sus hitos reales.
//!
//! En gaia-maker una civilización avanza de edad por una experiencia tecnológica que crece con la
//! población. En La Tierra cada asentamiento acumula años de desarrollo, y solo los acumula
//! mientras se cumple la condición natural de la edad siguiente y el asentamiento crece o se
//! mantiene. Los años que hacen falta son los que pasaron en la historia real entre un hito y el
//! siguiente; si las condiciones fallan (clima inestable, sin bosques, sin carbón al alcance, la
//! población en declive), la edad siguiente se retrasa o no llega.
//!
//! - Edad de Piedra → Bronce: la agricultura necesita un clima estable, como el del Holoceno
//!   (Richerson, Boyd y Bettinger, 2001). Empezó hace unos 11.700 años y el bronce llegó hacia el
//!   3300 a. C.: 6.400 años.
//! - Bronce → Hierro: fundir hierro pide carbón vegetal, y por tanto bosques cerca. Hacia el
//!   1200 a. C.: 2.100 años.
//! - Hierro → Industrial: la máquina de vapor quema carbón, el carbono enterrado de los bosques y
//!   turberas antiguos. Hacia 1760: 2.960 años.
//! - Industrial → Atómica: 1945, 185 años.
//! - Atómica → Espacial: el Sputnik, 1957, 12 años.
//!
//! El juego no simula los ciclos glaciares del Cuaternario, así que la parte real de la
//! estabilidad del clima viene de la reconstrucción: antes del Holoceno el clima cambiaba de
//! siglo en siglo. La partida añade la suya: si su temperatura media oscila, tampoco hay
//! agricultura.

use super::*;
use num_traits::FromPrimitive;
use std::collections::VecDeque;

/// Inicio del Holoceno [Ma]: desde entonces el clima real es estable.
pub const MA_HOLOCENO: f64 = -0.0117;
/// Ciclos de temperatura media que se miran para saber si el clima de la partida es estable.
pub const CICLOS_ESTABILIDAD: usize = 20;
/// Oscilación máxima de la temperatura media [K] en esos ciclos para que el clima sea estable.
pub const OSCILACION_MAXIMA: f32 = 1.5;
/// Distancia [casillas, unos 300 km cada una] a la que un asentamiento encuentra bosques.
const DISTANCIA_RECURSOS: i32 = 2;
/// Distancia a la que un asentamiento encuentra carbón, unos 4.000 km: lo que alcanzan el comercio
/// y las rutas de la Edad del Hierro (rutas marítimas y caravanas de miles de kilómetros).
///
/// La condición es de toda la civilización, no de cada asentamiento: en la historia real la
/// industria empezó junto al carbón (Gran Bretaña), adonde los humanos habían llegado decenas de
/// miles de años antes, y el saber del hierro llegaba por comercio a quien vivía junto a él. En
/// el juego los primeros asentamientos del Hierro pueden nacer lejos del carbón; si la condición
/// fuera solo suya, la industria se retrasaba milenios (1 de cada 7 partidas).
const DISTANCIA_CARBON: i32 = 14;
/// Años de retroceso, por año de declive, de un asentamiento que decae.
const RETROCESO: f32 = 0.5;
/// Años de retroceso acumulados con los que un asentamiento pierde su edad.
const PERDER_EDAD: f32 = -500.0;

/// Años de desarrollo que necesita un asentamiento de cada edad para pasar a la siguiente.
pub const ANOS_EDAD: [f32; CivilizationAge::LEN - 1] = [6_400.0, 2_100.0, 2_960.0, 185.0, 12.0];

/// Condición natural para pasar de la edad `edad` a la siguiente.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Condicion {
    ClimaEstable,
    Bosques,
    Carbon,
    Ninguna,
}

pub fn condicion(edad: CivilizationAge) -> Condicion {
    match edad {
        CivilizationAge::Stone => Condicion::ClimaEstable,
        CivilizationAge::Bronze => Condicion::Bosques,
        CivilizationAge::Iron => Condicion::Carbon,
        _ => Condicion::Ninguna,
    }
}

/// Guarda la temperatura media del ciclo para medir la estabilidad del clima.
pub fn registrar_temperatura(planet: &mut Planet) {
    let temp = planet.stat.average_air_temp;
    let t = &mut planet.temperaturas_recientes;
    t.push_back(temp);
    while t.len() > CICLOS_ESTABILIDAD {
        t.pop_front();
    }
}

/// true si el clima de la partida no ha oscilado en los últimos ciclos y el real era estable.
pub fn clima_estable(planet: &Planet, temperaturas: &VecDeque<f32>) -> bool {
    if geologia::ma(planet.cycles) < MA_HOLOCENO || temperaturas.len() < CICLOS_ESTABILIDAD {
        return false;
    }
    let max = temperaturas.iter().copied().fold(f32::MIN, f32::max);
    let min = temperaturas.iter().copied().fold(f32::MAX, f32::min);
    max - min <= OSCILACION_MAXIMA
}

fn cerca(planet: &Planet, sim: &Sim, p: Coords, d: i32, f: impl Fn(&Tile) -> bool) -> bool {
    for dy in -d..=d {
        for dx in -d..=d {
            if let Some(q) = sim.convert_p_cyclic(p + Coords::new(dx, dy))
                && f(&planet.map[q])
            {
                return true;
            }
        }
    }
    false
}

fn hay_carbon(planet: &Planet, sim: &Sim, p: Coords, params: &Params) -> bool {
    cerca(planet, sim, p, DISTANCIA_CARBON, |t| {
        t.biome.is_land() && t.buried_carbon > params.sim.buried_carbon_energy_threshold
    })
}

/// true si algún asentamiento humano vive cerca del carbón. Solo se mira cuando hay asentamientos
/// en la Edad del Hierro, que son los que lo necesitan.
pub fn carbon_al_alcance(planet: &Planet, sim: &Sim, params: &Params) -> bool {
    let Ok(humano) = AnimalId::from(super::especies::HUMANO) else {
        return false;
    };
    let humanos = || {
        planet
            .map
            .iter_idx()
            .filter_map(move |p| match &planet.map[p].structure {
                Some(Structure::Settlement(s)) if s.id == humano => Some((p, s.age)),
                _ => None,
            })
    };
    humanos().any(|(_, edad)| edad == CivilizationAge::Iron)
        && humanos().any(|(p, _)| hay_carbon(planet, sim, p, params))
}

pub fn se_cumple(c: Condicion, planet: &Planet, sim: &Sim, p: Coords, params: &Params) -> bool {
    match c {
        Condicion::ClimaEstable => clima_estable(planet, &planet.temperaturas_recientes),
        Condicion::Bosques => cerca(planet, sim, p, DISTANCIA_RECURSOS, |t| {
            matches!(
                t.biome,
                Biome::BorealForest | Biome::TemperateForest | Biome::TropicalRainforest
            )
        }),
        Condicion::Carbon => sim.carbon_al_alcance || hay_carbon(planet, sim, p, params),
        Condicion::Ninguna => true,
    }
}

/// Avance de edad de un asentamiento de La Tierra. Devuelve la edad nueva si cambia.
pub fn avanzar(
    settlement: &mut Settlement,
    planet: &Planet,
    sim: &Sim,
    p: Coords,
    params: &Params,
    normalized_pop: f32,
) -> Option<CivilizationAge> {
    let age = settlement.age as usize;
    let anos = geologia::anos_por_ciclo(planet.cycles) as f32;
    let crece = matches!(
        settlement.state,
        SettlementState::Growing | SettlementState::Stable
    ) && normalized_pop >= 0.99;

    if !crece {
        settlement.tech_exp -= anos * RETROCESO;
    } else if age < CivilizationAge::LEN - 1
        && se_cumple(condicion(settlement.age), planet, sim, p, params)
    {
        settlement.tech_exp += anos;
    }

    if age < CivilizationAge::LEN - 1 && settlement.tech_exp >= ANOS_EDAD[age] {
        settlement.age = CivilizationAge::from_usize(age + 1).unwrap();
        // Los años que sobran cuentan para la edad siguiente.
        settlement.tech_exp -= ANOS_EDAD[age];
        // Cada edad sostiene más gente en el mismo lugar (la agricultura, el arado, la
        // industria): el asentamiento empieza la nueva con la población propia de ella.
        settlement.pop = settlement
            .pop
            .max(params.sim.settlement_init_pop[settlement.age as usize]);
        settlement.change_state(SettlementState::Growing);
        Some(settlement.age)
    } else if age > 0 && settlement.tech_exp < PERDER_EDAD {
        settlement.age = CivilizationAge::from_usize(age - 1).unwrap();
        settlement.tech_exp = 0.0;
        Some(settlement.age)
    } else {
        None
    }
}

/// Años seguidos sin que ningún asentamiento de la edad más avanzada cumpla la condición de la
/// siguiente para avisar al jugador de por qué no llega.
pub const ANOS_AVISO_DETENIDA: f32 = 1_000.0;

/// Seguimiento de los hitos que se retrasan, para avisar una vez por edad.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Hitos {
    /// Edad más avanzada de los asentamientos humanos en el último ciclo.
    pub edad: u8,
    /// Años seguidos sin que se cumpla la condición de la edad siguiente.
    pub anos_detenida: f32,
    /// Edades ya avisadas (bit i = edad i).
    pub avisadas: u8,
}

/// Mira si la civilización humana está detenida por una condición natural y avisa de cuál.
pub fn vigilar(planet: &mut Planet, sim: &Sim, params: &Params) {
    if !guardian::activo(planet) {
        return;
    }
    let Some(humano) = AnimalId::from(super::especies::HUMANO).ok() else {
        return;
    };
    let mut edad = None;
    let mut posiciones = Vec::new();
    for p in planet.map.iter_idx() {
        if let Some(Structure::Settlement(s)) = &planet.map[p].structure
            && s.id == humano
        {
            if edad.is_none_or(|e| s.age > e) {
                edad = Some(s.age);
                posiciones.clear();
            }
            if Some(s.age) == edad {
                posiciones.push(p);
            }
        }
    }
    let Some(edad) = edad else {
        return;
    };
    let anos = geologia::anos_por_ciclo(planet.cycles) as f32;
    let c = condicion(edad);
    // Antes del Holoceno el clima real no era estable: la agricultura no se espera todavía.
    let esperada = c != Condicion::Ninguna
        && !(c == Condicion::ClimaEstable && geologia::ma(planet.cycles) < MA_HOLOCENO);
    let detenida = esperada && !posiciones.iter().any(|&p| se_cumple(c, planet, sim, p, params));
    let h = &mut planet.hitos;
    if h.edad != edad as u8 {
        h.edad = edad as u8;
        h.anos_detenida = 0.0;
    }
    if detenida {
        h.anos_detenida += anos;
    } else {
        h.anos_detenida = 0.0;
    }
    let bit = 1u8 << (edad as u8);
    if h.anos_detenida >= ANOS_AVISO_DETENIDA && h.avisadas & bit == 0 {
        h.avisadas |= bit;
        planet
            .reports
            .append(planet.cycles, ReportContent::EventEdadDetenida { edad });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Los años que separan los hitos suman lo que pasó desde el inicio del Holoceno hasta el
    /// Sputnik (1957, 68 años antes del presente del juego, 2025).
    #[test]
    fn anos_de_la_historia() {
        let total: f32 = ANOS_EDAD.iter().sum();
        assert_eq!(total, 11_657.0);
        assert!((-MA_HOLOCENO * 1e6 - total as f64 - 68.0).abs() < 50.0);
    }

    /// El carbón cuenta para la Edad del Hierro si algún asentamiento humano vive cerca, aunque
    /// los del Hierro estén lejos.
    #[test]
    fn carbon_de_la_civilizacion() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let sim = Sim::new(&planet, &params);
        let humano = AnimalId::from(super::super::especies::HUMANO).unwrap();
        let umbral = params.sim.buried_carbon_energy_threshold;
        for tile in planet.map.iter_mut() {
            tile.biome = Biome::Grassland;
            tile.buried_carbon = 0.0;
            tile.structure = None;
        }
        let asentamiento = |age| {
            Some(Structure::Settlement(Settlement {
                id: humano,
                age,
                ..Default::default()
            }))
        };
        let hierro = Coords::new(0, 0);
        let piedra = Coords::new(40, 30);
        planet.map[hierro].structure = asentamiento(CivilizationAge::Iron);
        planet.map[Coords::new(42, 30)].buried_carbon = umbral * 2.0;
        assert!(!hay_carbon(&planet, &sim, hierro, &params));
        // Nadie vive cerca del carbón
        assert!(!carbon_al_alcance(&planet, &sim, &params));
        // Un asentamiento de la Edad de Piedra junto al carbón: el Hierro lo alcanza por comercio
        planet.map[piedra].structure = asentamiento(CivilizationAge::Stone);
        assert!(carbon_al_alcance(&planet, &sim, &params));
        // Sin asentamientos del Hierro no hace falta mirarlo
        planet.map[hierro].structure = asentamiento(CivilizationAge::Bronze);
        assert!(!carbon_al_alcance(&planet, &sim, &params));
    }
}
