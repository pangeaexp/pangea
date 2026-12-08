//! Reloj geológico de Pangea: fecha de cada ciclo, eras, periodos y extinciones por fecha.
//!
//! La partida empieza hace 500 millones de años y cada ciclo son 50.000 años, salvo en el
//! Antropoceno, donde el reloj va mucho más despacio (25 años por ciclo durante 400 ciclos) para
//! que haya tiempo de reaccionar. La fecha se calcula a partir de `planet.cycles`, así que las
//! partidas guardadas no necesitan datos nuevos: una partida antigua sigue en la fecha que le
//! corresponde por sus ciclos.

use super::*;

/// Fecha del ciclo 0, en millones de años (negativo: en el pasado).
pub const MA_INICIO: f64 = -500.0;
/// Millones de años que dura un ciclo (50.000 años).
pub const MA_POR_CICLO: f64 = 0.05;
/// Con cuántos ciclos de antelación se avisa de una extinción (2 millones de años).
pub const CICLOS_AVISO_EXTINCION: u64 = 40;

/// Ciclo del presente (0 Ma), donde empieza el Antropoceno.
pub const CICLO_PRESENTE: u64 = 10_000;
/// Ciclos que dura el Antropoceno.
pub const CICLOS_ANTROPOCENO: u64 = 400;
/// Millones de años que dura un ciclo en el Antropoceno (25 años).
pub const MA_POR_CICLO_ANTROPOCENO: f64 = 0.000025;
/// Fecha del final del Antropoceno (dentro de 10.000 años).
pub const MA_FIN_ANTROPOCENO: f64 = CICLOS_ANTROPOCENO as f64 * MA_POR_CICLO_ANTROPOCENO;
/// Primer ciclo después del Antropoceno.
pub const CICLO_FIN_ANTROPOCENO: u64 = CICLO_PRESENTE + CICLOS_ANTROPOCENO;

/// Fecha en millones de años del ciclo dado (negativo: en el pasado).
pub fn ma(cycles: u64) -> f64 {
    if cycles <= CICLO_PRESENTE {
        MA_INICIO + cycles as f64 * MA_POR_CICLO
    } else if cycles <= CICLO_FIN_ANTROPOCENO {
        (cycles - CICLO_PRESENTE) as f64 * MA_POR_CICLO_ANTROPOCENO
    } else {
        MA_FIN_ANTROPOCENO + (cycles - CICLO_FIN_ANTROPOCENO) as f64 * MA_POR_CICLO
    }
}

/// Primer ciclo cuya fecha alcanza `ma`.
pub fn ciclo_de(ma: f64) -> u64 {
    if ma <= 0.0 {
        ((ma - MA_INICIO) / MA_POR_CICLO).round().max(0.0) as u64
    } else if ma <= MA_FIN_ANTROPOCENO {
        CICLO_PRESENTE + (ma / MA_POR_CICLO_ANTROPOCENO).round() as u64
    } else {
        CICLO_FIN_ANTROPOCENO + ((ma - MA_FIN_ANTROPOCENO) / MA_POR_CICLO).round() as u64
    }
}

/// true durante el Antropoceno.
pub fn en_antropoceno(cycles: u64) -> bool {
    (CICLO_PRESENTE..CICLO_FIN_ANTROPOCENO).contains(&cycles)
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
    // El Antropoceno no es una época oficial (se rechazó en 2024); en el juego es una era corta.
    Periodo {
        id: "antropoceno",
        era: "antropoceno",
        inicio: 0.0,
    },
    // Después del Antropoceno los nombres son del juego, no de la ciencia.
    Periodo {
        id: "porvenir",
        era: "futuro",
        inicio: MA_FIN_ANTROPOCENO,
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
    /// La sexta extinción: la empujan los humanos. Cuanto más terreno ocupa la civilización,
    /// mayor es la pérdida, y sus emisiones suben el CO₂.
    Humana,
    /// Calor de Pangea 2: el supercontinente, el CO₂ de sus volcanes y un Sol más brillante.
    Calor,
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

/// Las cinco grandes extinciones conocidas (Our World in Data, Mass extinctions), la sexta del
/// Antropoceno y tres futuras. Las futuras mezclan ciencia e invención: el calor de Pangea 2 viene
/// de Farnsworth y otros (2023); el impacto se basa en lo que ya pasó; la anoxia al cerrarse el
/// Atlántico es una invención del juego inspirada en el Pérmico, y el texto lo dice.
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
    Extincion {
        id: "sexta",
        ma: 0.009,
        // Mínimo; la pérdida real depende del terreno que ocupen los humanos (perdida_humana).
        perdida: 0.35,
        causa: Causa::Humana,
    },
    Extincion {
        id: "impacto-futuro",
        ma: 120.0,
        perdida: 0.6,
        causa: Causa::Impacto,
    },
    Extincion {
        id: "anoxia-atlantico",
        ma: 180.0,
        perdida: 0.7,
        causa: Causa::Anoxia,
    },
    Extincion {
        id: "calor-pangea-2",
        ma: 240.0,
        perdida: 0.85,
        causa: Causa::Calor,
    },
];

pub fn extincion(id: &str) -> Option<&'static Extincion> {
    EXTINCIONES.iter().find(|e| e.id == id)
}

/// Millones de años entre el aviso de una extinción y su llegada.
pub fn ma_aviso(e: &Extincion) -> f64 {
    let ciclo = ciclo_de(e.ma);
    e.ma - ma(ciclo.saturating_sub(CICLOS_AVISO_EXTINCION))
}

/// Avanza el reloj geológico tras sumar un ciclo: periodos nuevos, avisos y extinciones.
pub fn advance(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    let cycles = planet.cycles;

    // Llegan los humanos con el Antropoceno.
    if cycles == CICLO_PRESENTE {
        llegan_humanos(planet, sim, params);
    }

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
    let perdida_base = match e.causa {
        Causa::Humana => perdida_humana(planet, sim),
        _ => e.perdida,
    };
    // Los linajes que siguen sin especie visible también sufren el golpe.
    super::especies::golpe_a_linajes_ocultos(planet, sim, perdida_base);
    // Los arrecifes y bosques reforzados por el guardián reciben solo una parte del golpe.
    let golpe = super::guardian::golpe_por_casilla(planet);

    // Golpe directo a la vida
    let mut antes = 0u32;
    let mut perdidos = 0u32;
    let mut carbono_liberado = 0.0;
    for p in planet.map.iter_idx() {
        let perdida = perdida_base * golpe[p];
        let tile = &mut planet.map[p];
        for animal in tile.animal.iter_mut() {
            if animal.is_some() {
                antes += 1;
                if sim.rng.random_bool(perdida as f64) {
                    *animal = None;
                    perdidos += 1;
                }
            }
        }
        // La biomasa perdida no desaparece del ciclo del carbono: la mitad se quema o se
        // descompone y vuelve al aire, y la otra mitad queda enterrada en la casilla.
        let perdida = tile.biomass * perdida * 0.5;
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
        Causa::Humana => {
            // Emisiones acumuladas y deforestación.
            escalar_gas(planet, GasKind::CarbonDioxide, 1.3);
            planet.atmo.aerosol += 0.2;
        }
        Causa::Calor => {
            // CO₂ de los volcanes del supercontinente. El Sol más brillante ya lo pone
            // naturaleza::multiplicador_sol.
            escalar_gas(planet, GasKind::CarbonDioxide, 2.5);
        }
    }

    (antes > 0).then(|| (perdidos as f32 / antes as f32 * 100.0).round() as u32)
}

/// Pérdida de la sexta extinción: un 35 % más la mitad de la fracción de tierra firme que ocupa
/// la civilización, hasta un 85 %.
fn perdida_humana(planet: &Planet, sim: &Sim) -> f32 {
    let mut tierra = 0u32;
    let mut ocupada = 0u32;
    for p in planet.map.iter_idx() {
        if planet.map[p].biome.is_land() {
            tierra += 1;
            if sim.domain[p].is_some() {
                ocupada += 1;
            }
        }
    }
    let fraccion = if tierra > 0 {
        ocupada as f32 / tierra as f32
    } else {
        0.0
    };
    (0.35 + 0.5 * fraccion).min(0.85)
}

/// Settlements que reciben los humanos al llegar el Antropoceno.
const ASENTAMIENTOS_HUMANOS: usize = 8;

/// Empieza el Antropoceno. Si ya hay una civilización, se convierte en la humanidad y sube a la
/// edad industrial. Si no la hay, la humanidad aparece a partir del animal de tierra con más
/// población, con varios asentamientos industriales en tierra firme habitable.
fn llegan_humanos(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    let industrial = CivilizationAge::Industrial;
    let pop_industrial = params.sim.settlement_init_pop[industrial as usize];

    // Civilización existente con más asentamientos
    let mut cuenta: FnvHashMap<AnimalId, u32> = FnvHashMap::default();
    for tile in planet.map.iter() {
        if let Some(Structure::Settlement(s)) = &tile.structure {
            *cuenta.entry(s.id).or_default() += 1;
        }
    }
    if let Some((&id, _)) = cuenta.iter().max_by_key(|(id, n)| (**n, **id)) {
        for tile in planet.map.iter_mut() {
            if let Some(Structure::Settlement(s)) = &mut tile.structure
                && s.id == id
                && s.age < industrial
            {
                s.age = industrial;
                s.pop = s.pop.max(pop_industrial);
            }
        }
        let nombre = planet.civ_name(id);
        planet.reports.append(
            planet.cycles,
            ReportContent::EventLleganHumanos { id, nombre },
        );
        return;
    }

    // Animal de tierra con más población; si no hay ninguno, el primero de tierra por nombre.
    let mut poblacion: FnvHashMap<AnimalId, f32> = FnvHashMap::default();
    for tile in planet.map.iter() {
        for a in tile.animal.iter().flatten() {
            if matches!(params.animals[&a.id].habitat, AnimalHabitat::Land) {
                *poblacion.entry(a.id).or_default() += a.n;
            }
        }
    }
    // Si la evolución ha llegado a los humanos, son ellos.
    let humano = AnimalId::from("humano").unwrap();
    let id = poblacion
        .contains_key(&humano)
        .then_some(humano)
        .or_else(|| {
            poblacion
                .iter()
                .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0)))
                .map(|(id, _)| *id)
        })
        .or_else(|| {
            let mut ids: Vec<_> = params
                .animals
                .iter()
                .filter(|(_, attr)| matches!(attr.habitat, AnimalHabitat::Land))
                .map(|(id, _)| *id)
                .collect();
            ids.sort();
            ids.first().copied()
        });
    let Some(id) = id else {
        planet
            .reports
            .append(planet.cycles, ReportContent::EventSinCivilizacion {});
        return;
    };
    let attr = &params.animals[&id];

    // Casillas de tierra libres donde ese animal puede vivir por temperatura y oxígeno. Si no
    // hay ninguna (por ejemplo, sin oxígeno en el aire), la humanidad no llega a aparecer.
    let edad_bonus = params.sim.civ_temp_bonus[industrial as usize];
    let mut candidatas: Vec<Coords> = planet
        .map
        .iter_idx()
        .filter(|&p| {
            let tile = &planet.map[p];
            tile.biome.is_land()
                && tile.structure.is_none()
                && super::animal::calc_cap_by_atmo_temp(planet, p, attr, params, edad_bonus) > 0.5
        })
        .collect();
    if candidatas.is_empty() {
        planet
            .reports
            .append(planet.cycles, ReportContent::EventSinCivilizacion {});
        return;
    }

    let nombre = t!("geologia/humanidad");
    planet.civs.entry(id).or_default().name = Some(nombre.clone());
    for _ in 0..ASENTAMIENTOS_HUMANOS {
        if candidatas.is_empty() {
            break;
        }
        let i = sim.rng.random_range(0..candidatas.len());
        let p = candidatas.swap_remove(i);
        planet.map[p].structure = Some(Structure::Settlement(Settlement {
            id,
            age: industrial,
            pop: pop_industrial,
            ..Default::default()
        }));
    }
    planet.reports.append(
        planet.cycles,
        ReportContent::EventLleganHumanos { id, nombre },
    );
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
        assert_eq!(periodo(ma(0)).id, "cambrico");
        assert_eq!(periodo(-252.0).id, "permico");
        assert_eq!(periodo(-251.9).id, "triasico");
        assert_eq!(periodo(10.0).era, "futuro");
    }

    #[test]
    fn reloj_del_antropoceno() {
        assert_eq!(ma(CICLO_PRESENTE), 0.0);
        assert_eq!(periodo(ma(CICLO_PRESENTE)).id, "antropoceno");
        assert_eq!(periodo(ma(CICLO_PRESENTE)).era, "antropoceno");
        assert!((ma(CICLO_FIN_ANTROPOCENO) - 0.01).abs() < 1e-9);
        assert_eq!(periodo(ma(CICLO_FIN_ANTROPOCENO)).id, "porvenir");
        assert_eq!(periodo(ma(CICLO_FIN_ANTROPOCENO - 1)).id, "antropoceno");
        for c in [
            0, 5_000, 10_000, 10_001, 10_200, 10_400, 10_401, 12_000, 15_400,
        ] {
            assert_eq!(ciclo_de(ma(c)), c, "{c}");
        }
        assert_eq!(ciclo_de(250.0), 15_400);
        assert!(en_antropoceno(CICLO_PRESENTE));
        assert!(!en_antropoceno(CICLO_FIN_ANTROPOCENO));
    }

    #[test]
    fn extinciones_futuras() {
        let sexta = extincion("sexta").unwrap();
        assert!(en_antropoceno(ciclo_de(sexta.ma)));
        assert!(en_antropoceno(ciclo_de(sexta.ma) - CICLOS_AVISO_EXTINCION));
        assert!(ma_aviso(sexta) < 0.01);
        for id in ["impacto-futuro", "anoxia-atlantico", "calor-pangea-2"] {
            let e = extincion(id).unwrap();
            assert_eq!(periodo(e.ma).era, "futuro", "{id}");
            assert!((ma_aviso(e) - 2.0).abs() < 0.05, "{id}");
        }
    }

    #[test]
    fn extinciones_en_su_periodo() {
        for e in EXTINCIONES.iter().filter(|e| e.ma < 0.0) {
            assert!(ciclo_de(e.ma) > CICLOS_AVISO_EXTINCION);
            assert_eq!(periodo(e.ma).id, e.id, "{}", e.id);
        }
    }

    /// Partida de La Tierra que llega al Antropoceno, usa el guardián y pasa la sexta extinción.
    #[test]
    fn antropoceno_guardian_y_sexta() {
        use super::super::guardian::{self, AccionGuardian};
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        assert!(guardian::activo(&planet));
        assert_eq!(planet.guardian.energia, guardian::ENERGIA_INICIAL);

        // Unos ciclos para que haya vida
        for _ in 0..30 {
            planet.advance(&mut sim, &params);
        }
        let energia = planet.guardian.energia;
        assert!(energia > guardian::ENERGIA_INICIAL);

        // Siembra animales de tierra en toda la tierra firme para la prueba
        let zorro = AnimalId::from("fox").unwrap();
        for tile in planet.map.iter_mut() {
            if tile.biome.is_land() {
                tile.animal[params.animals[&zorro].size as usize] = Some(Animal {
                    id: zorro,
                    n: 0.5,
                    evo_exp: 0.0,
                });
            }
        }

        // Aire respirable para la prueba
        let (lo, hi) = params.sim.livable_oxygen_range[params.animals[&zorro].size as usize];
        let o2 = planet.atmo.partial_pressure(GasKind::Oxygen);
        let masa = planet.atmo.mass(GasKind::Oxygen);
        planet
            .atmo
            .set_mass(GasKind::Oxygen, masa * (lo + hi) / 2.0 / o2);
        for _ in 0..3 {
            planet.advance(&mut sim, &params);
        }
        eprintln!(
            "O₂ {} (vivible {lo}..{hi}), temperatura media {} K",
            planet.atmo.partial_pressure(GasKind::Oxygen),
            planet.stat.average_air_temp
        );

        // Antropoceno
        planet.cycles = CICLO_PRESENTE - 1;
        sim.capitulos.clear();
        planet.advance(&mut sim, &params);
        assert_eq!(planet.cycles, CICLO_PRESENTE);
        assert!(!planet.civs.is_empty(), "llegan los humanos");
        let asentamientos = planet
            .map
            .iter()
            .filter(|t| matches!(t.structure, Some(Structure::Settlement(_))))
            .count();
        assert!(asentamientos >= 1);
        assert!(sim.capitulos.iter().any(|c| matches!(c,
            ReportContent::EventEraNueva { era, .. } if era == "antropoceno")));

        // Guardián: un refugio donde más animales hay alrededor
        let n_animales = |planet: &Planet, q: Coords| planet.map[q].animal.iter().flatten().count();
        let p = planet
            .map
            .iter_idx()
            .max_by_key(|&c| {
                let mut n = 0;
                for dy in -2..=2 {
                    for dx in -2..=2 {
                        if let Some(q) = sim.convert_p_cyclic(c + Coords::new(dx, dy)) {
                            n += n_animales(&planet, q);
                        }
                    }
                }
                n
            })
            .unwrap();
        planet.guardian.energia = guardian::ENERGIA_MAX;
        // Solo se refuerza un bosque donde lo hay
        planet.map[p].biome = Biome::Desert;
        assert!(!planet.guardian_actuar(AccionGuardian::Bosque, p, &mut sim, &params));
        planet.map[p].biome = Biome::TemperateForest;
        assert!(planet.guardian_actuar(AccionGuardian::Bosque, p, &mut sim, &params));
        assert_eq!(planet.guardian.refugios.len(), 1);
        assert_eq!(planet.guardian.energia, guardian::ENERGIA_MAX - 30.0);

        // Sexta extinción: el golpe directo, dentro y fuera del refugio
        let sexta = extincion("sexta").unwrap();
        let protegidas = guardian::casillas_protegidas(&planet);
        let contar = |planet: &Planet, dentro: bool| {
            planet
                .map
                .iter_idx()
                .filter(|&q| protegidas[q] == dentro)
                .map(|q| planet.map[q].animal.iter().flatten().count())
                .sum::<usize>() as f32
        };
        let (dentro0, fuera0) = (contar(&planet, true), contar(&planet, false));
        let perdidos = extinguir(&mut planet, &mut sim, &params, sexta).expect("había animales");
        let (dentro1, fuera1) = (contar(&planet, true), contar(&planet, false));
        eprintln!("sexta: {perdidos} %, refugio {dentro0}→{dentro1}, fuera {fuera0}→{fuera1}");
        assert!((25..=85).contains(&perdidos), "{perdidos}");
        assert!(dentro0 > 0.0);
        assert!(dentro0 >= 20.0, "{dentro0}");
        assert!(dentro1 > 0.0 && fuera1 < fuera0);
        let golpe = guardian::golpe_por_casilla(&planet);
        assert_eq!(golpe[p], guardian::GOLPE_EN_REFUGIO);
        assert_eq!(golpe.iter().filter(|g| **g < 1.0).count(), 25);

        // Y por el reloj: llega en su ciclo con su informe
        planet.cycles = ciclo_de(sexta.ma) - 1;
        planet.advance(&mut sim, &params);
        assert!(planet.reports.iter().any(|r| matches!(&r.content,
            ReportContent::EventExtincion { id, .. } if id == "sexta")));

        // Turbera: entierra biomasa
        let q = planet
            .map
            .iter_idx()
            .find(|&q| planet.map[q].biome.is_land() && !protegidas[q])
            .unwrap();
        planet.map[q].biomass = 10.0;
        planet.map[q].rainfall = 1500.0;
        planet.guardian.energia = guardian::ENERGIA_MAX;
        assert!(planet.guardian_actuar(AccionGuardian::Turbera, q, &mut sim, &params));
        let enterrado = planet.map[q].buried_carbon;
        guardian::advance(&mut planet);
        assert!(planet.map[q].biomass < 10.0);
        assert!(planet.map[q].buried_carbon > enterrado);

        // Arrecife: solo en mar cálido y fértil; retira CO₂
        let m = planet
            .map
            .iter_idx()
            .find(|&m| planet.map[m].biome.is_sea())
            .unwrap();
        planet.map[m].fertility = 0.0;
        assert!(!planet.guardian_actuar(AccionGuardian::Arrecife, m, &mut sim, &params));
        planet.map[m].fertility = 40.0;
        planet.map[m].sea_temp = 298.0;
        assert!(planet.guardian_actuar(AccionGuardian::Arrecife, m, &mut sim, &params));
        let co2 = planet.atmo.mass(GasKind::CarbonDioxide);
        guardian::advance(&mut planet);
        assert!(planet.atmo.mass(GasKind::CarbonDioxide) < co2);

        // Las extinciones futuras se aplican sin fallar
        for id in ["impacto-futuro", "anoxia-atlantico", "calor-pangea-2"] {
            extinguir(&mut planet, &mut sim, &params, extincion(id).unwrap());
        }

        // Las partidas guardadas antes cargan con los valores por defecto de los campos nuevos.
        planet.guardian = guardian::Guardian {
            energia: 0.0,
            refugios: Vec::new(),
        };
        planet.linajes_ocultos.clear();
        let mut datos = rmp_serde::to_vec(&planet).unwrap();
        // Planet es un array de 15 campos; los tres últimos son guardian ([0.0f32, []]),
        // linajes_ocultos ([]) y linajes_al_dia (true).
        assert_eq!(datos[0], 0x9f);
        assert!(datos.ends_with(&[0x90, 0xc3]));
        // Sin linajes ocultos (partidas del PR 12 al 14)
        datos.truncate(datos.len() - 2);
        datos[0] = 0x9d;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert!(vieja.linajes_ocultos.is_empty());
        assert!(!vieja.linajes_al_dia);
        assert_eq!(vieja.cycles, planet.cycles);
        // Sin guardián (antes del PR 12)
        let cola = [0x92, 0xca, 0, 0, 0, 0, 0x90];
        assert!(datos.ends_with(&cola));
        datos.truncate(datos.len() - cola.len());
        datos[0] = 0x9c;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert_eq!(vieja.guardian.energia, guardian::ENERGIA_INICIAL);
        assert_eq!(vieja.cycles, planet.cycles);
    }

    /// Recorrido largo de La Tierra sin jugador: imprime O₂, CO₂, temperatura, biomasa y animales
    /// cada 10 millones de años. `cargo test recorrido -- --ignored --nocapture`
    /// (PANGEA_HASTA = ciclo final, por defecto el presente).
    #[test]
    #[ignore]
    fn recorrido() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        let hasta: u64 = std::env::var("PANGEA_HASTA")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(CICLO_PRESENTE);
        let t0 = std::time::Instant::now();
        eprintln!(
            "ciclo\tMa\tperiodo\tO2kPa\tCO2Pa\tT°C\tbiomasaGt\tenterradoGt\tanimales\tasent\ttierra%"
        );
        // Primera y última fecha en que se ve cada especie
        let mut vistas: std::collections::BTreeMap<String, (f64, f64)> = Default::default();
        while planet.cycles < hasta {
            planet.advance(&mut sim, &params);
            sim.capitulos.clear();
            if planet.cycles % 5 == 0 || en_antropoceno(planet.cycles) {
                let m = ma(planet.cycles);
                for t in planet.map.iter() {
                    for a in t.animal.iter().flatten() {
                        let v = vistas.entry(a.id.to_string()).or_insert((m, m));
                        v.1 = m;
                    }
                }
            }
            if planet.cycles % 200 == 0 {
                let animales: usize = planet
                    .map
                    .iter()
                    .map(|t| t.animal.iter().flatten().count())
                    .sum();
                let asent = planet
                    .map
                    .iter()
                    .filter(|t| matches!(t.structure, Some(Structure::Settlement(_))))
                    .count();
                let tierra = planet.map.iter().filter(|t| t.biome.is_land()).count() as f32
                    / planet.n_tile() as f32
                    * 100.0;
                eprintln!(
                    "{}\t{:.0}\t{}\t{:.1}\t{:.0}\t{:.1}\t{:.0}\t{:.0}\t{}\t{}\t{:.0}",
                    planet.cycles,
                    ma(planet.cycles),
                    periodo(ma(planet.cycles)).id,
                    planet.atmo.partial_pressure(GasKind::Oxygen) * 101.325,
                    planet.atmo.partial_pressure(GasKind::CarbonDioxide) * 101325.0,
                    planet.stat.average_air_temp - KELVIN_CELSIUS,
                    planet.stat.sum_biomass / 1e3,
                    planet.stat.sum_buried_carbon / 1e3,
                    animales,
                    asent,
                    tierra,
                );
            }
        }
        let mut biomas: std::collections::BTreeMap<String, usize> = Default::default();
        let (mut fert, mut lluvia, mut n) = (0.0, 0.0, 0.0);
        for t in planet.map.iter() {
            *biomas.entry(t.biome.as_ref().to_string()).or_default() += 1;
            if t.biome.is_land() {
                fert += t.fertility;
                lluvia += t.rainfall;
                n += 1.0;
            }
        }
        let mar: f32 = planet
            .map
            .iter()
            .filter(|t| t.biome.is_sea())
            .map(|t| t.fertility)
            .sum::<f32>()
            / planet.map.iter().filter(|t| t.biome.is_sea()).count().max(1) as f32;
        eprintln!("biomas {biomas:?}");
        eprintln!(
            "tierra: fertilidad media {:.1}, lluvia media {:.0}; mar: fertilidad media {mar:.1}; N2 {:.2} atm",
            fert / n,
            lluvia / n,
            planet.atmo.partial_pressure(GasKind::Nitrogen)
        );
        let mut vistas: Vec<_> = vistas.into_iter().collect();
        vistas.sort_by(|a, b| a.1.0.total_cmp(&b.1.0));
        for (id, (desde, hasta)) in vistas {
            let real = super::super::especies::especie(&id)
                .map(|e| format!("{} .. {:?}", e.desde, e.hasta))
                .unwrap_or_default();
            eprintln!("especie {id}\tvista {desde:.2} .. {hasta:.2} Ma\treal {real}");
        }
        eprintln!("linajes ocultos {:?}", planet.linajes_ocultos);
        eprintln!("{:?}", t0.elapsed());
    }
}
