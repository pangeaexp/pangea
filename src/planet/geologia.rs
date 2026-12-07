//! Reloj geológico de Pangea: fecha de cada ciclo, eras, periodos y extinciones por fecha.
//!
//! La partida empieza hace 500 millones de años y cada ciclo son 50.000 años. La fecha se
//! calcula a partir de `planet.cycles`, así que las partidas guardadas no necesitan datos
//! nuevos: una partida antigua sigue en la fecha que le corresponde por sus ciclos.

use super::*;

/// Fecha del ciclo 0, en millones de años (negativo: en el pasado).
pub const MA_INICIO: f64 = -500.0;
/// Millones de años que dura un ciclo (50.000 años).
pub const MA_POR_CICLO: f64 = 0.05;
/// Con cuántos ciclos de antelación se avisa de una extinción (2 millones de años).
pub const CICLOS_AVISO_EXTINCION: u64 = 40;

/// Fecha en millones de años del ciclo dado (negativo: en el pasado).
pub fn ma(cycles: u64) -> f64 {
    MA_INICIO + cycles as f64 * MA_POR_CICLO
}

/// Primer ciclo cuya fecha alcanza `ma`.
pub fn ciclo_de(ma: f64) -> u64 {
    ((ma - MA_INICIO) / MA_POR_CICLO).round().max(0.0) as u64
}

#[derive(Clone, Copy, Debug)]
pub struct Periodo {
    /// Clave de texto en `geologia/periodo/…`
    pub id: &'static str,
    /// Clave de texto en `geologia/era/…`
    pub era: &'static str,
    /// Inicio en millones de años
    pub inicio: f64,
}

/// Periodos de la escala geológica (ICS 2023), más los periodos futuros inventados por el juego.
pub const PERIODOS: &[Periodo] = &[
    Periodo {
        id: "cambrico",
        era: "paleozoico",
        inicio: -538.8,
    },
    Periodo {
        id: "ordovicico",
        era: "paleozoico",
        inicio: -485.4,
    },
    Periodo {
        id: "silurico",
        era: "paleozoico",
        inicio: -443.8,
    },
    Periodo {
        id: "devonico",
        era: "paleozoico",
        inicio: -419.2,
    },
    Periodo {
        id: "carbonifero",
        era: "paleozoico",
        inicio: -358.9,
    },
    Periodo {
        id: "permico",
        era: "paleozoico",
        inicio: -298.9,
    },
    Periodo {
        id: "triasico",
        era: "mesozoico",
        inicio: -251.9,
    },
    Periodo {
        id: "jurasico",
        era: "mesozoico",
        inicio: -201.4,
    },
    Periodo {
        id: "cretacico",
        era: "mesozoico",
        inicio: -145.0,
    },
    Periodo {
        id: "paleogeno",
        era: "cenozoico",
        inicio: -66.0,
    },
    Periodo {
        id: "neogeno",
        era: "cenozoico",
        inicio: -23.03,
    },
    Periodo {
        id: "cuaternario",
        era: "cenozoico",
        inicio: -2.58,
    },
    // Del presente en adelante los nombres son del juego, no de la ciencia.
    Periodo {
        id: "porvenir",
        era: "futuro",
        inicio: 0.0,
    },
    Periodo {
        id: "atlantico-menguante",
        era: "futuro",
        inicio: 50.0,
    },
    Periodo {
        id: "pangea-2",
        era: "futuro",
        inicio: 200.0,
    },
];

pub fn periodo(ma: f64) -> &'static Periodo {
    PERIODOS
        .iter()
        .rev()
        .find(|p| p.inicio <= ma)
        .unwrap_or(&PERIODOS[0])
}

#[derive(Clone, Copy, Debug)]
pub enum Causa {
    /// Enfriamiento y glaciación: baja el CO₂ y suben los aerosoles.
    Glaciacion,
    /// Anoxia de los océanos: baja el oxígeno y el CO₂.
    Anoxia,
    /// Grandes erupciones (traps): volcanes en una región, CO₂ y aerosoles.
    Vulcanismo { erupciones: u32 },
    /// Impacto de asteroide: polvo negro, incendios y aerosoles alrededor del impacto.
    Impacto,
}

#[derive(Clone, Copy, Debug)]
pub struct Extincion {
    /// Clave de texto en `geologia/extincion/…`
    pub id: &'static str,
    /// Fecha en millones de años
    pub ma: f64,
    /// Fracción de las poblaciones de animales que desaparecen en el golpe
    pub perdida: f32,
    pub causa: Causa,
}

/// Las cinco grandes extinciones conocidas (Our World in Data, Mass extinctions).
pub const EXTINCIONES: &[Extincion] = &[
    Extincion {
        id: "ordovicico",
        ma: -444.0,
        perdida: 0.86,
        causa: Causa::Glaciacion,
    },
    Extincion {
        id: "devonico",
        ma: -372.0,
        perdida: 0.75,
        causa: Causa::Anoxia,
    },
    Extincion {
        id: "permico",
        ma: -252.0,
        perdida: 0.96,
        causa: Causa::Vulcanismo { erupciones: 6 },
    },
    Extincion {
        id: "triasico",
        ma: -201.5,
        perdida: 0.80,
        causa: Causa::Vulcanismo { erupciones: 4 },
    },
    Extincion {
        id: "cretacico",
        ma: -66.1,
        perdida: 0.76,
        causa: Causa::Impacto,
    },
];

/// Avanza el reloj geológico tras sumar un ciclo: periodos nuevos, avisos y extinciones.
pub fn advance(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    let cycles = planet.cycles;

    // Primer ciclo de una partida nueva: abre el capítulo de la era inicial.
    if cycles == 1 {
        let p = periodo(ma(cycles));
        sim.capitulos.push(ReportContent::EventEraNueva {
            era: p.era.into(),
            periodo: p.id.into(),
        });
    }

    for (i, p) in PERIODOS.iter().enumerate() {
        if cycles != ciclo_de(p.inicio) || cycles == 0 {
            continue;
        }
        let content = ReportContent::EventPeriodoNuevo {
            periodo: p.id.into(),
        };
        planet.reports.append(cycles, content);
        let era_nueva = i > 0 && PERIODOS[i - 1].era != p.era;
        if era_nueva {
            sim.capitulos.push(ReportContent::EventEraNueva {
                era: p.era.into(),
                periodo: p.id.into(),
            });
        }
    }

    for e in EXTINCIONES {
        let ciclo = ciclo_de(e.ma);
        if ciclo >= CICLOS_AVISO_EXTINCION && cycles == ciclo - CICLOS_AVISO_EXTINCION {
            let content = ReportContent::EventExtincionCerca { id: e.id.into() };
            planet.reports.append(cycles, content.clone());
            sim.capitulos.push(content);
        }
        if cycles == ciclo {
            let perdidos = extinguir(planet, sim, params, e);
            let content = ReportContent::EventExtincion {
                id: e.id.into(),
                perdidos,
            };
            planet.reports.append(cycles, content.clone());
            sim.capitulos.push(content);
        }
    }
}

/// Aplica una extinción. Devuelve el porcentaje de poblaciones de animales perdidas, o None si
/// no había animales.
fn extinguir(planet: &mut Planet, sim: &mut Sim, params: &Params, e: &Extincion) -> Option<u32> {
    // Golpe directo a la vida
    let mut antes = 0u32;
    let mut perdidos = 0u32;
    let mut carbono_liberado = 0.0;
    for tile in planet.map.iter_mut() {
        for animal in tile.animal.iter_mut() {
            if animal.is_some() {
                antes += 1;
                if sim.rng.random_bool(e.perdida as f64) {
                    *animal = None;
                    perdidos += 1;
                }
            }
        }
        // La biomasa perdida no desaparece del ciclo del carbono: la mitad se quema o se
        // descompone y vuelve al aire, y la otra mitad queda enterrada en la casilla.
        let perdida = tile.biomass * e.perdida * 0.5;
        tile.biomass -= perdida;
        let carbono = perdida * sim.biomass_density_to_mass();
        carbono_liberado += carbono * 0.5;
        tile.buried_carbon += carbono * 0.5;
    }
    planet.atmo.release_carbon(carbono_liberado);

    // Causa, traducida a las palancas del clima
    match e.causa {
        Causa::Glaciacion => {
            escalar_gas(planet, GasKind::CarbonDioxide, 0.5);
            planet.atmo.aerosol += 0.5;
        }
        Causa::Anoxia => {
            escalar_gas(planet, GasKind::Oxygen, 0.8);
            escalar_gas(planet, GasKind::CarbonDioxide, 0.7);
        }
        Causa::Vulcanismo { erupciones } => {
            let centro = punto_al_azar(planet, sim);
            for _ in 0..erupciones {
                let p = punto_cercano(sim, centro, 5);
                let event = super::geological_event::volcanic_eruption_tile_event(
                    planet, sim, params, true,
                );
                planet.map[p].tile_events.insert(event);
            }
        }
        Causa::Impacto => {
            // Invierno de impacto: el polvo y el hollín en la atmósfera tapan el sol en todo
            // el planeta (más aerosoles, más nubes). No se usa el polvo negro de gaia-maker,
            // que oscurece el suelo y lo calienta.
            let centro = punto_al_azar(planet, sim);
            for _ in 0..24 {
                let p = punto_cercano(sim, centro, 6);
                if planet.map[p].biome.is_land() {
                    planet.map[p].tile_events.insert(TileEvent::Fire);
                }
            }
            planet.atmo.aerosol += 1.0;
        }
    }

    (antes > 0).then(|| (perdidos as f32 / antes as f32 * 100.0).round() as u32)
}

fn escalar_gas(planet: &mut Planet, kind: GasKind, factor: f32) {
    let mass = planet.atmo.mass(kind);
    planet.atmo.set_mass(kind, mass * factor);
}

fn punto_al_azar(planet: &Planet, sim: &mut Sim) -> Coords {
    let (w, h) = planet.map.size();
    Coords::new(
        sim.rng.random_range(0..w) as i32,
        sim.rng.random_range(0..h) as i32,
    )
}

fn punto_cercano(sim: &mut Sim, centro: Coords, radio: i32) -> Coords {
    loop {
        let d = Coords::new(
            sim.rng.random_range(-radio..=radio),
            sim.rng.random_range(-radio..=radio),
        );
        if let Some(p) = sim.convert_p_cyclic(centro + d) {
            return p;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fechas() {
        assert_eq!(ma(0), -500.0);
        assert_eq!(ciclo_de(0.0), 10_000);
        assert_eq!(ciclo_de(250.0), 15_000);
        assert_eq!(periodo(ma(0)).id, "cambrico");
        assert_eq!(periodo(-252.0).id, "permico");
        assert_eq!(periodo(-251.9).id, "triasico");
        assert_eq!(periodo(10.0).era, "futuro");
    }

    #[test]
    fn extinciones_en_su_periodo() {
        for e in EXTINCIONES {
            assert!(ciclo_de(e.ma) > CICLOS_AVISO_EXTINCION);
            assert_eq!(periodo(e.ma).id, e.id, "{}", e.id);
        }
    }
}
