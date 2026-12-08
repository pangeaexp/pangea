//! El guardián de la vida: el papel del jugador en el planeta «La Tierra hace 500 millones de
//! años». No mueve los continentes ni evita las extinciones: tiene una reserva de energía que
//! se recarga sola y la gasta en tres acciones que dan opciones a la vida.
//!
//! - Refugio: protege una zona durante un tiempo; en una extinción allí se pierde mucho menos.
//! - Dispersión: lleva los animales de una casilla a casillas cercanas donde pueden vivir.
//! - Alivio climático: empuja el clima de todo el planeta hacia el templado.
//!
//! Los datos van en `Planet::guardian`, el último campo del planeta, con valor por defecto, así
//! que las partidas guardadas antes de esto siguen cargando.

use super::*;

/// Energía máxima del guardián.
pub const ENERGIA_MAX: f32 = 100.0;
/// Energía con la que empieza una partida (también una partida antigua que no la tenía).
pub const ENERGIA_INICIAL: f32 = 50.0;
/// Energía que se recarga en cada ciclo.
pub const ENERGIA_POR_CICLO: f32 = 0.1;
/// Radio de un refugio, en casillas.
pub const RADIO_REFUGIO: i32 = 2;
/// Ciclos que dura un refugio (15 millones de años fuera del Antropoceno).
pub const CICLOS_REFUGIO: u64 = 300;
/// Refugios activos a la vez como máximo.
pub const MAX_REFUGIOS: usize = 5;
/// Parte del golpe de una extinción que llega a una casilla protegida por un refugio.
pub const GOLPE_EN_REFUGIO: f32 = 0.2;
/// Distancia máxima a la que la dispersión lleva los animales, en casillas.
const RADIO_DISPERSION: i32 = 6;
/// Casillas nuevas que puede ocupar cada animal en una dispersión.
const DESTINOS_DISPERSION: usize = 6;
/// Temperatura media que el alivio climático considera templada [K] (15 °C) y margen.
const TEMP_TEMPLADA: f32 = 288.15;
const MARGEN_TEMPLADO: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[derive(strum::EnumIter, strum::AsRefStr)]
#[strum(serialize_all = "kebab-case")]
pub enum AccionGuardian {
    Refugio,
    Dispersion,
    Alivio,
}

impl AccionGuardian {
    pub fn coste(self) -> f32 {
        match self {
            AccionGuardian::Refugio => 30.0,
            AccionGuardian::Dispersion => 20.0,
            AccionGuardian::Alivio => 50.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Refugio {
    pub p: Coords,
    /// Ciclo en el que deja de proteger
    pub hasta: u64,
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

/// Recarga la energía y retira los refugios que han caducado.
pub fn advance(planet: &mut Planet) {
    if !activo(planet) {
        return;
    }
    let g = &mut planet.guardian;
    g.energia = (g.energia + ENERGIA_POR_CICLO).min(ENERGIA_MAX);
    let cycles = planet.cycles;
    g.refugios.retain(|r| r.hasta > cycles);
}

/// Casillas protegidas por algún refugio activo.
pub fn casillas_protegidas(planet: &Planet) -> Array2d<bool> {
    let (w, h) = planet.map.size();
    let mut protegidas = Array2d::new(w, h, false);
    for r in &planet.guardian.refugios {
        for dy in -RADIO_REFUGIO..=RADIO_REFUGIO {
            for dx in -RADIO_REFUGIO..=RADIO_REFUGIO {
                if let Some(p) = convertir_ciclico(planet, r.p + Coords::new(dx, dy)) {
                    protegidas[p] = true;
                }
            }
        }
    }
    protegidas
}

/// Coordenadas dentro del mapa, dando la vuelta en horizontal.
fn convertir_ciclico(planet: &Planet, p: Coords) -> Option<Coords> {
    let (w, h) = planet.map.size();
    if p.1 < 0 || p.1 >= h as i32 {
        return None;
    }
    Some(Coords::new(p.0.rem_euclid(w as i32), p.1))
}

/// Por qué no se puede hacer una acción ahora, o None si se puede.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Impedimento {
    FaltaEnergia,
    DemasiadosRefugios,
    SinAnimales,
}

impl Planet {
    pub fn guardian_impedimento(
        &self,
        accion: AccionGuardian,
        p: Option<Coords>,
    ) -> Option<Impedimento> {
        if self.guardian.energia < accion.coste() {
            return Some(Impedimento::FaltaEnergia);
        }
        match accion {
            AccionGuardian::Refugio if self.guardian.refugios.len() >= MAX_REFUGIOS => {
                Some(Impedimento::DemasiadosRefugios)
            }
            AccionGuardian::Dispersion => match p {
                Some(p) if self.map[p].animal.iter().any(|a| a.is_some()) => None,
                Some(_) => Some(Impedimento::SinAnimales),
                None => None,
            },
            _ => None,
        }
    }

    /// Hace una acción del guardián en la casilla `p`. Devuelve true si se ha hecho.
    pub fn guardian_actuar(
        &mut self,
        accion: AccionGuardian,
        p: Coords,
        sim: &mut Sim,
        params: &Params,
    ) -> bool {
        if !activo(self) || self.guardian_impedimento(accion, Some(p)).is_some() {
            return false;
        }
        let hecho = match accion {
            AccionGuardian::Refugio => {
                self.guardian.refugios.retain(|r| r.p != p);
                self.guardian.refugios.push(Refugio {
                    p,
                    hasta: self.cycles + CICLOS_REFUGIO,
                });
                true
            }
            AccionGuardian::Dispersion => dispersar(self, p, sim, params),
            AccionGuardian::Alivio => {
                aliviar_clima(self);
                true
            }
        };
        if hecho {
            self.guardian.energia -= accion.coste();
        }
        hecho
    }
}

/// Capacidad mínima de una casilla para que la dispersión lleve animales allí.
const CAPACIDAD_MINIMA: f32 = 0.1;

/// true si el animal puede vivir en la casilla: hábitat, temperatura, oxígeno y comida (la misma
/// capacidad que usa la simulación de animales), para no gastar energía en animales que
/// desaparecerían en el ciclo siguiente.
fn habitable(planet: &Planet, p: Coords, attr: &AnimalAttr, params: &Params) -> bool {
    super::animal::calc_cap(planet, p, attr, params) >= CAPACIDAD_MINIMA
}

fn dispersar(planet: &mut Planet, origen: Coords, sim: &mut Sim, params: &Params) -> bool {
    let animales: Vec<Animal> = planet.map[origen].animal.iter().flatten().copied().collect();
    let mut colocados = 0;
    for animal in animales {
        let attr = &params.animals[&animal.id];
        let size = attr.size as usize;
        let mut destinos = 0;
        for _ in 0..60 {
            if destinos >= DESTINOS_DISPERSION {
                break;
            }
            let d = Coords::new(
                sim.rng.random_range(-RADIO_DISPERSION..=RADIO_DISPERSION),
                sim.rng.random_range(-RADIO_DISPERSION..=RADIO_DISPERSION),
            );
            let Some(p) = convertir_ciclico(planet, origen + d) else {
                continue;
            };
            if planet.map[p].animal[size].is_some() || !habitable(planet, p, attr, params) {
                continue;
            }
            planet.map[p].animal[size] = Some(Animal {
                id: animal.id,
                n: 0.1,
                evo_exp: 0.0,
            });
            destinos += 1;
            colocados += 1;
        }
    }
    colocados > 0
}

/// Empuja el clima hacia el templado: si hace calor baja el CO₂, si hace frío lo sube, y en
/// los dos casos limpia buena parte de los aerosoles.
fn aliviar_clima(planet: &mut Planet) {
    let temp = planet.stat.average_air_temp;
    let co2 = planet.atmo.mass(GasKind::CarbonDioxide);
    if temp > TEMP_TEMPLADA + MARGEN_TEMPLADO {
        planet.atmo.set_mass(GasKind::CarbonDioxide, co2 * 0.7);
    } else if temp < TEMP_TEMPLADA - MARGEN_TEMPLADO {
        planet.atmo.set_mass(GasKind::CarbonDioxide, co2 * 1.4);
    }
    planet.atmo.aerosol *= 0.3;
}
