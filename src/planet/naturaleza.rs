//! Mecanismos naturales de La Tierra: el clima y el aire cambian solos, como en la historia real.
//!
//! - Sol que se vuelve más brillante (Gough, 1981): hace 500 millones de años daba un 4 % menos de
//!   luz y dentro de 250 millones dará un 2 % más.
//! - Termostato de las rocas: los volcanes echan CO₂ y la meteorización de los silicatos lo retira,
//!   más deprisa cuanto más calor hace y más CO₂ hay. El CO₂ retirado acaba en carbonatos.
//! - Oxígeno: la fotosíntesis del mar y de la tierra, con el carbono orgánico que queda enterrado,
//!   lo produce; la meteorización de las rocas que lo oxidan lo consume.
//!
//! Los volcanes y el enterramiento de cada época se ajustan para que, sin perturbaciones, el aire
//! se acerque a la reconstrucción real de cada periodo (modelos GEOCARBSULF de Berner y COPSE de
//! Lenton y otros, 2018). Si el clima del juego está más caliente que el real, la meteorización
//! retira más CO₂; si una extinción o los humanos echan CO₂, tarda millones de años en volver.

use super::misc::linear_interpolation;
use super::*;
use geom::Direction;

/// Constante de tiempo de los mecanismos: fracción del desequilibrio que se corrige en un ciclo
/// de 50.000 años (unos 1,5 millones de años para corregir dos tercios).
const VELOCIDAD: f64 = 0.03;
/// Sensibilidad de la meteorización a la temperatura (por grado), como en GEOCARB.
const METEORIZACION_POR_GRADO: f64 = 0.09;

/// Referencia real de un periodo: fecha del centro del periodo [Ma], oxígeno [% del aire],
/// CO₂ [ppm] y temperatura media [°C]. Oxígeno y CO₂: valores medios por periodo de Berner
/// (GEOCARBSULF) y Royer. Temperatura: aproximada de Scotese y otros (2021), Phanerozoic
/// paleotemperatures.
#[derive(Clone, Copy, Debug)]
pub struct Referencia {
    pub ma: f64,
    pub o2: f64,
    pub co2: f64,
    pub temp: f64,
}

pub const REFERENCIAS: &[Referencia] = &[
    Referencia {
        ma: -512.0,
        o2: 12.5,
        co2: 4500.0,
        temp: 27.0,
    }, // Cámbrico
    Referencia {
        ma: -464.0,
        o2: 13.5,
        co2: 4200.0,
        temp: 24.0,
    }, // Ordovícico
    Referencia {
        ma: -431.0,
        o2: 14.0,
        co2: 4500.0,
        temp: 22.0,
    }, // Silúrico
    Referencia {
        ma: -389.0,
        o2: 15.0,
        co2: 2200.0,
        temp: 23.0,
    }, // Devónico
    Referencia {
        ma: -329.0,
        o2: 32.5,
        co2: 800.0,
        temp: 16.0,
    }, // Carbonífero
    Referencia {
        ma: -275.0,
        o2: 23.0,
        co2: 900.0,
        temp: 20.0,
    }, // Pérmico
    Referencia {
        ma: -227.0,
        o2: 16.0,
        co2: 1750.0,
        temp: 26.0,
    }, // Triásico
    Referencia {
        ma: -173.0,
        o2: 26.0,
        co2: 1950.0,
        temp: 22.0,
    }, // Jurásico
    Referencia {
        ma: -105.0,
        o2: 30.0,
        co2: 1700.0,
        temp: 24.0,
    }, // Cretácico
    Referencia {
        ma: -45.0,
        o2: 26.0,
        co2: 500.0,
        temp: 22.0,
    }, // Paleógeno
    Referencia {
        ma: -13.0,
        o2: 21.5,
        co2: 280.0,
        temp: 17.0,
    }, // Neógeno
    Referencia {
        ma: -1.0,
        o2: 20.9,
        co2: 280.0,
        temp: 14.0,
    }, // Cuaternario
];

/// Referencia interpolada para una fecha. Del presente en adelante se mantiene la actual.
pub fn referencia(ma: f64) -> Referencia {
    let primera = REFERENCIAS[0];
    let ultima = *REFERENCIAS.last().unwrap();
    if ma <= primera.ma {
        return primera;
    }
    if ma >= ultima.ma {
        return Referencia { ma, ..ultima };
    }
    let i = REFERENCIAS.iter().position(|r| r.ma > ma).unwrap();
    let (a, b) = (REFERENCIAS[i - 1], REFERENCIAS[i]);
    let t = (ma - a.ma) / (b.ma - a.ma);
    let mezcla = |x: f64, y: f64| x + (y - x) * t;
    Referencia {
        ma,
        o2: mezcla(a.o2, b.o2),
        // El CO₂ varía en escala logarítmica
        co2: (a.co2.ln() + (b.co2.ln() - a.co2.ln()) * t).exp(),
        temp: mezcla(a.temp, b.temp),
    }
}

/// Brillo del Sol respecto al actual (Gough, 1981): S(t) = S₀ / (1 + 0,4 (1 − t/t₀)).
pub fn brillo_sol(ma: f64) -> f64 {
    const EDAD_SOL_MA: f64 = 4570.0;
    1.0 / (1.0 + 0.4 * (1.0 - (EDAD_SOL_MA + ma) / EDAD_SOL_MA))
}

/// Multiplicador de la luz del Sol respecto al inicio de la partida (el planeta La Tierra ya
/// empieza con la constante solar de hace 500 millones de años).
pub fn multiplicador_sol(cycles: u64) -> f32 {
    (brillo_sol(geologia::ma(cycles)) / brillo_sol(geologia::MA_INICIO)) as f32
}

/// Fracción de un ciclo normal (50.000 años) que dura este ciclo.
fn duracion_relativa(cycles: u64) -> f64 {
    geologia::ma_por_ciclo(cycles) / geologia::MA_POR_CICLO
}

/// Las primeras plantas terrestres (esporas de hepáticas, Ordovícico medio).
pub const MA_PLANTAS_TERRESTRES: f64 = -470.0;

/// Los primeros bosques (Devónico medio). Antes, las plantas de tierra son pequeñas.
pub const MA_BOSQUES: f64 = -385.0;
/// Fertilidad máxima de la tierra antes de los bosques (musgos y plantas pequeñas).
const FERTILIDAD_SIN_BOSQUES: f32 = 15.0;
/// Fertilidad que gana en un ciclo una casilla colonizada por la vida (suelo o plancton).
const FORMACION_SUELO: f32 = 2.0;
/// Probabilidad por ciclo de que las plantas colonicen una casilla de tierra vecina.
const PROB_COLONIZAR: f64 = 0.1;
/// Fertilidad a partir de la cual una casilla de tierra tiene plantas que se extienden.
const FERTILIDAD_COLONIZADA: f32 = 5.0;

/// La vida microscópica y las plantas forman suelo y alimentan el mar. El plancton del mar
/// existe desde el principio; desde el Ordovícico las plantas colonizan la tierra desde la costa
/// y, desde el Devónico, con bosques. En gaia-maker la fertilidad solo crece a partir de casillas
/// vecinas fértiles o de biomasa (el jugador la ponía con edificios), así que sin esto el planeta
/// se quedaría sin vida.
/// Tope de fertilidad de la tierra firme según la época, solo en La Tierra:
/// sin suelo antes de las plantas terrestres y limitado antes de los bosques.
pub fn tope_fertilidad_tierra(planet: &Planet) -> Option<f32> {
    if !guardian::activo(planet) {
        return None;
    }
    let ma = geologia::ma(planet.cycles);
    if ma < MA_PLANTAS_TERRESTRES {
        Some(0.0)
    } else if ma < MA_BOSQUES {
        Some(FERTILIDAD_SIN_BOSQUES)
    } else {
        None
    }
}

fn formar_suelo(planet: &mut Planet, sim: &mut Sim, params: &Params, dt: f32) {
    let ma = geologia::ma(planet.cycles);
    let plantas = ma >= MA_PLANTAS_TERRESTRES;
    let bosques = ma >= MA_BOSQUES;
    let nitrogeno = linear_interpolation(
        &params.sim.nitrogen_fertility_table,
        planet.atmo.partial_pressure(GasKind::Nitrogen),
    );
    let colonizada = |planet: &Planet, q: Coords| {
        let t = &planet.map[q];
        t.biome.is_sea() || t.fertility >= FERTILIDAD_COLONIZADA
    };
    let mut crecer = Vec::new();
    for p in planet.map.iter_idx() {
        let tile = &planet.map[p];
        let vida = if tile.biome.is_sea() {
            true
        } else if plantas && tile.biome.is_land() {
            tile.fertility >= FERTILIDAD_COLONIZADA
                || (Direction::FOUR_DIRS.iter().any(|d| {
                    sim.convert_p_cyclic(p + d.as_coords())
                        .is_some_and(|q| colonizada(planet, q))
                }) && sim.rng.random_bool(PROB_COLONIZAR))
        } else {
            false
        };
        if !vida {
            continue;
        }
        let mut max = 100.0
            * linear_interpolation(&params.sim.temperature_fertility_table, tile.temp)
            * linear_interpolation(&params.sim.humidity_fertility_table, sim.humidity[p])
            * nitrogeno;
        if tile.biome.is_land() && !bosques {
            max = max.min(FERTILIDAD_SIN_BOSQUES);
        }
        if tile.fertility < max {
            crecer.push((p, max));
        }
    }
    for (p, max) in crecer {
        let f = &mut planet.map[p].fertility;
        *f = (*f + FORMACION_SUELO * dt).min(max);
    }
}

/// Aplica los mecanismos naturales en un ciclo.
pub fn advance(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    if !guardian::activo(planet) {
        return;
    }
    formar_suelo(planet, sim, params, duracion_relativa(planet.cycles) as f32);
    let r = referencia(geologia::ma(planet.cycles));
    let dt = duracion_relativa(planet.cycles);
    let atm = planet.atmo.atm() as f64;
    if atm <= 0.0 {
        return;
    }
    let temp = (planet.stat.average_air_temp - KELVIN_CELSIUS) as f64;

    // Termostato de las rocas (CO₂). El CO₂ de los fósiles quemados lo retiran sus propios
    // sumideros (`antropoceno`), así que aquí solo cuenta el natural.
    let masa_total = planet.atmo.mass(GasKind::CarbonDioxide) as f64;
    let humano = (planet.carbono_humano.exceso() as f64).min(masa_total * 0.9);
    let masa = masa_total - humano;
    let co2 = if masa_total > 0.0 {
        planet.atmo.partial_pressure(GasKind::CarbonDioxide) as f64 * masa / masa_total
    } else {
        0.0
    };
    let co2_ref = r.co2 * 1e-6 * atm;
    if co2 > 0.0 {
        let meteorizacion =
            (co2 / co2_ref).sqrt() * (METEORIZACION_POR_GRADO * (temp - r.temp)).exp();
        let masa_ref = masa * co2_ref / co2;
        let cambio = (VELOCIDAD * dt * (1.0 - meteorizacion)).clamp(-0.5, 0.5) * masa_ref;
        planet.atmo.set_mass(
            GasKind::CarbonDioxide,
            ((masa + cambio).max(masa * 0.1) + humano) as f32,
        );
    }

    // Oxígeno: enterramiento de carbono orgánico frente a meteorización oxidativa
    let o2 = planet.atmo.partial_pressure(GasKind::Oxygen) as f64 / atm;
    let o2_ref = r.o2 / 100.0;
    let masa = planet.atmo.mass(GasKind::Oxygen) as f64;
    let masa_ref = if o2 > 0.0 {
        masa * o2_ref / o2
    } else {
        planet.atmo.total_mass() as f64 * o2_ref
    };
    let consumo = (o2 / o2_ref).sqrt();
    let cambio = (VELOCIDAD * dt * (1.0 - consumo)).clamp(-0.5, 0.5) * masa_ref;
    planet
        .atmo
        .set_mass(GasKind::Oxygen, (masa + cambio).max(0.0) as f32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sol_de_gough() {
        assert!((brillo_sol(0.0) - 1.0).abs() < 1e-9);
        assert!((brillo_sol(-500.0) - 0.958).abs() < 0.002);
        assert!((brillo_sol(250.0) - 1.022).abs() < 0.002);
    }

    #[test]
    fn sin_suelo_en_tierra_antes_de_las_plantas() {
        use crate::planet::{Sim, start_planet_to_start_params};
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        // Mar muy fértil junto a la costa: no debe pasar suelo a la tierra antes de −470 Ma
        for tile in planet.map.iter_mut() {
            tile.fertility = if tile.biome.is_sea() { 100.0 } else { 0.0 };
        }
        // Solo la simulación de biomas, sin deriva: la costa no se mueve
        for _ in 0..200 {
            // Clima templado y húmedo para que el suelo pudiera crecer
            for p in planet.map.iter_idx() {
                planet.map[p].temp = 293.0;
                sim.humidity[p] = 1000.0;
            }
            super::super::biome::sim_biome(&mut planet, &mut sim, &params);
            for tile in planet.map.iter_mut() {
                if tile.biome.is_sea() {
                    tile.fertility = 100.0;
                }
            }
        }
        assert!(geologia::ma(planet.cycles) < MA_PLANTAS_TERRESTRES);
        let max = planet
            .map
            .iter()
            .filter(|t| t.biome.is_land())
            .map(|t| t.fertility)
            .fold(0.0f32, f32::max);
        assert_eq!(max, 0.0);
    }

    #[test]
    fn referencias() {
        assert_eq!(referencia(-600.0).o2, 12.5);
        assert!((referencia(-329.0).o2 - 32.5).abs() < 1e-9);
        assert_eq!(referencia(100.0).co2, 280.0);
        let r = referencia(-300.0);
        assert!(r.o2 > 23.0 && r.o2 < 32.5);
    }
}
