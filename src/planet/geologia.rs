//! Reloj geológico de Pangea: fecha de cada ciclo, eras, periodos y extinciones por fecha.
//!
//! La partida empieza hace 500 millones de años y cada ciclo son 50.000 años. En el Cuaternario
//! el reloj se frena por tramos para que quepa la historia humana: 10.000 años por ciclo desde
//! hace 2,6 millones de años, 1.000 desde la aparición de los humanos, 50 desde el inicio del
//! Holoceno y 5 en los últimos 300 años. El Antropoceno va a 25 años por ciclo durante 400 ciclos
//! y después el reloj vuelve a 50.000 años por ciclo.
//!
//! Las partidas guardadas con el reloj anterior (sin tramos en el Cuaternario) se convierten al
//! cargarlas por su fecha (`migrar_reloj`).

use super::*;

/// Fecha del ciclo 0, en millones de años (negativo: en el pasado).
pub const MA_INICIO: f64 = -500.0;
/// Millones de años que dura un ciclo normal (50.000 años).
pub const MA_POR_CICLO: f64 = 0.05;
/// Con cuántos ciclos de antelación se avisa de una extinción (2 millones de años).
pub const CICLOS_AVISO_EXTINCION: u64 = 40;

/// Tramo del reloj: desde la fecha `desde` [Ma], `ciclos` ciclos de `ma_por_ciclo` cada uno.
struct Tramo {
    desde: f64,
    ciclos: u64,
    ma_por_ciclo: f64,
}

/// Tramos del reloj desde el inicio de la partida hasta el final del Antropoceno. Después, ciclos
/// normales.
const TRAMOS: [Tramo; 6] = [
    // −500 Ma a −2,6 Ma (inicio del Cuaternario): 50.000 años por ciclo
    Tramo {
        desde: MA_INICIO,
        ciclos: 9_948,
        ma_por_ciclo: MA_POR_CICLO,
    },
    // −2,6 Ma a −300.000 años (los primeros Homo sapiens): 10.000 años por ciclo
    Tramo {
        desde: -2.6,
        ciclos: 230,
        ma_por_ciclo: 0.01,
    },
    // −300.000 a −12.000 años (inicio del Holoceno, 11.700 años): 1.000 años por ciclo
    Tramo {
        desde: -0.3,
        ciclos: 288,
        ma_por_ciclo: 0.001,
    },
    // −12.000 a −300 años: 50 años por ciclo
    Tramo {
        desde: -0.012,
        ciclos: 234,
        ma_por_ciclo: 0.000_05,
    },
    // −300 años al presente: 5 años por ciclo
    Tramo {
        desde: -0.000_3,
        ciclos: 60,
        ma_por_ciclo: 0.000_005,
    },
    // Antropoceno: 25 años por ciclo durante 10.000 años
    Tramo {
        desde: 0.0,
        ciclos: CICLOS_ANTROPOCENO,
        ma_por_ciclo: MA_POR_CICLO_ANTROPOCENO,
    },
];

/// Ciclo del presente (0 Ma), donde empieza el Antropoceno.
pub const CICLO_PRESENTE: u64 = 9_948 + 230 + 288 + 234 + 60;
/// Ciclos que dura el Antropoceno.
pub const CICLOS_ANTROPOCENO: u64 = 400;
/// Millones de años que dura un ciclo en el Antropoceno (25 años).
pub const MA_POR_CICLO_ANTROPOCENO: f64 = 0.000025;
/// Fecha del final del Antropoceno (dentro de 10.000 años).
pub const MA_FIN_ANTROPOCENO: f64 = CICLOS_ANTROPOCENO as f64 * MA_POR_CICLO_ANTROPOCENO;
/// Primer ciclo después del Antropoceno.
pub const CICLO_FIN_ANTROPOCENO: u64 = CICLO_PRESENTE + CICLOS_ANTROPOCENO;
/// Versión del reloj que guardan las partidas nuevas (`Planet::reloj`).
pub const RELOJ_ACTUAL: u8 = 1;

/// Fecha en millones de años del ciclo dado (negativo: en el pasado).
pub fn ma(cycles: u64) -> f64 {
    let mut inicio = 0;
    for t in &TRAMOS {
        if cycles < inicio + t.ciclos {
            return t.desde + (cycles - inicio) as f64 * t.ma_por_ciclo;
        }
        inicio += t.ciclos;
    }
    MA_FIN_ANTROPOCENO + (cycles - inicio) as f64 * MA_POR_CICLO
}

/// Primer ciclo cuya fecha alcanza `ma`.
pub fn ciclo_de(ma: f64) -> u64 {
    let mut inicio = 0;
    for (i, t) in TRAMOS.iter().enumerate() {
        let fin = TRAMOS.get(i + 1).map(|s| s.desde).unwrap_or(MA_FIN_ANTROPOCENO);
        if ma < fin - t.ma_por_ciclo / 2.0 {
            let n = ((ma - t.desde) / t.ma_por_ciclo).round().max(0.0) as u64;
            return inicio + n;
        }
        inicio += t.ciclos;
    }
    inicio + ((ma - MA_FIN_ANTROPOCENO) / MA_POR_CICLO).round().max(0.0) as u64
}

/// Millones de años que dura el ciclo dado.
pub fn ma_por_ciclo(cycles: u64) -> f64 {
    ma(cycles + 1) - ma(cycles)
}

/// Años que dura el ciclo dado.
pub fn anos_por_ciclo(cycles: u64) -> f64 {
    ma_por_ciclo(cycles) * 1e6
}

/// true durante el Antropoceno.
#[allow(dead_code)]
pub fn en_antropoceno(cycles: u64) -> bool {
    (CICLO_PRESENTE..CICLO_FIN_ANTROPOCENO).contains(&cycles)
}

/// Fecha de un ciclo con el reloj de las partidas antiguas (sin tramos en el Cuaternario).
fn ma_reloj_0(cycles: u64) -> f64 {
    const PRESENTE: u64 = 10_000;
    const FIN: u64 = PRESENTE + CICLOS_ANTROPOCENO;
    if cycles <= PRESENTE {
        MA_INICIO + cycles as f64 * MA_POR_CICLO
    } else if cycles <= FIN {
        (cycles - PRESENTE) as f64 * MA_POR_CICLO_ANTROPOCENO
    } else {
        MA_FIN_ANTROPOCENO + (cycles - FIN) as f64 * MA_POR_CICLO
    }
}

/// Convierte una partida guardada con el reloj anterior: pasa sus ciclos al reloj actual por su
/// fecha, y con ellos el final de las zonas reforzadas por el guardián.
pub fn migrar_reloj(planet: &mut Planet) {
    if planet.reloj >= RELOJ_ACTUAL {
        return;
    }
    let convertir = |c: u64| ciclo_de(ma_reloj_0(c));
    let antes = planet.cycles;
    planet.cycles = convertir(antes);
    for r in planet.guardian.refugios.iter_mut() {
        // Lo que le quedaba, en ciclos, se mantiene.
        r.hasta = planet.cycles + r.hasta.saturating_sub(antes);
    }
    if planet.cycles != antes {
        // Las muestras de la historia se fechan contando hacia atrás desde el ciclo actual: con el
        // reloj nuevo caerían en fechas que no son las suyas.
        planet.stat.clear_history();
    }
    planet.reloj = RELOJ_ACTUAL;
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
            let perdida = extinguir(planet, sim, params, e);
            predicciones::resolver_extincion(planet, e.id, perdida);
            let content = ReportContent::EventExtincion {
                id: e.id.into(),
                perdidos: perdida.map(|p| p.porcentaje()),
            };
            planet.reports.append(cycles, content.clone());
            sim.capitulos.push(content);
        }
    }
}

/// Poblaciones de animales antes de una extinción y cuántas se perdieron.
#[derive(Clone, Copy, Debug)]
pub struct Perdida {
    pub perdidos: u32,
    pub antes: u32,
}

impl Perdida {
    /// Porcentaje exacto de poblaciones perdidas.
    pub fn fraccion(&self) -> f64 {
        self.perdidos as f64 / self.antes as f64 * 100.0
    }

    /// Porcentaje redondeado, para los informes.
    pub fn porcentaje(&self) -> u32 {
        self.fraccion().round() as u32
    }

    /// Sobreviven más de la mitad de las poblaciones (se decide con los recuentos, sin redondear).
    pub fn mayoria_sobrevive(&self) -> bool {
        self.perdidos * 2 < self.antes
    }
}

/// Aplica una extinción. Devuelve las poblaciones de animales perdidas, o None si no había
/// animales.
fn extinguir(
    planet: &mut Planet,
    sim: &mut Sim,
    params: &Params,
    e: &Extincion,
) -> Option<Perdida> {
    let perdida_base = perdida_esperada(planet, sim, e);
    // Los linajes que siguen sin especie visible también sufren el golpe.
    super::especies::golpe_a_linajes_ocultos(planet, sim, perdida_base);
    let con_descendencia = super::especies::en_el_mapa_con_descendencia(planet);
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
    super::especies::rescatar_linajes(planet, sim, &con_descendencia, perdida_base);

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
            // Las emisiones ya las lleva `antropoceno`, año a año; aquí queda la contaminación.
            planet.atmo.aerosol += 0.2;
        }
        Causa::Calor => {
            // CO₂ de los volcanes del supercontinente. El Sol más brillante ya lo pone
            // naturaleza::multiplicador_sol.
            escalar_gas(planet, GasKind::CarbonDioxide, 2.5);
        }
    }

    (antes > 0).then_some(Perdida { perdidos, antes })
}

/// Fracción de las poblaciones de animales que se espera perder en una extinción, sin contar los
/// refugios del guardián.
pub(super) fn perdida_esperada(planet: &Planet, sim: &Sim, e: &Extincion) -> f32 {
    match e.causa {
        Causa::Humana => perdida_humana(planet, sim),
        _ => e.perdida,
    }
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

/// Empieza el Antropoceno. La humanidad no se crea aquí ni cambia de edad: llega al presente en
/// la edad a la que la hayan llevado sus hitos (ver `edades`).
fn llegan_humanos(planet: &mut Planet, _sim: &mut Sim, params: &Params) {
    let id = AnimalId::from(super::especies::HUMANO).unwrap();
    super::especies::civilizacion_humana(planet, params);
    if let Some(civ) = planet.civs.get(&id) {
        let edad = civ.most_advanced_age;
        let nombre = planet.civ_name(id);
        planet.reports.append(
            planet.cycles,
            ReportContent::EventLleganHumanos { id, nombre },
        );
        if edad < CivilizationAge::Industrial {
            planet.reports.append(
                planet.cycles,
                ReportContent::EventPresenteSinIndustria { edad },
            );
        }
    } else if super::especies::linaje_vivo(planet, id) {
        // Hay humanos, pero en ningún sitio pueden formar una civilización (aire o clima).
        planet
            .reports
            .append(planet.cycles, ReportContent::EventSinCivilizacion {});
    } else {
        planet
            .reports
            .append(planet.cycles, ReportContent::EventSinHumanos {});
    }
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
        assert_eq!(ciclo_de(0.0), CICLO_PRESENTE);
        // Los tramos del Cuaternario empiezan en su fecha
        assert_eq!(ma(9_948), -2.6);
        assert_eq!(ma(9_948 + 230), -0.3);
        assert!((ma(ciclo_de(-0.0117)) + 0.0117).abs() < 1e-9);
        assert_eq!(anos_por_ciclo(5_000).round(), 50_000.0);
        assert_eq!(anos_por_ciclo(9_950).round(), 10_000.0);
        assert_eq!(anos_por_ciclo(10_300).round(), 1_000.0);
        assert_eq!(anos_por_ciclo(CICLO_PRESENTE - 100).round(), 50.0);
        assert_eq!(anos_por_ciclo(CICLO_PRESENTE - 1).round(), 5.0);
        assert_eq!(anos_por_ciclo(CICLO_PRESENTE).round(), 25.0);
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
        for c in 0..CICLO_FIN_ANTROPOCENO + 2_000 {
            assert_eq!(ciclo_de(ma(c)), c, "{c}");
        }
        assert_eq!(ciclo_de(250.0), CICLO_FIN_ANTROPOCENO + 5_000);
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
    fn fecha_del_aviso_no_es_el_tiempo_que_falta() {
        let sexta = extincion("sexta").unwrap();
        let impacto = ciclo_de(sexta.ma);
        let aviso = impacto - CICLOS_AVISO_EXTINCION;

        assert_eq!((ma(aviso) * 1e6).round() as u64, 8_000);
        assert_eq!((ma(impacto) * 1e6).round() as u64, 9_000);
        assert_eq!((ma_aviso(sexta) * 1e6).round() as u64, 1_000);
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

        // Siembra humanos en toda la tierra firme para la prueba
        let zorro = AnimalId::from("humano").unwrap();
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
        let humano = AnimalId::from("humano").unwrap();
        assert!(
            planet.civs.contains_key(&humano),
            "los humanos forman su civilización"
        );
        // Sin salto de edad: llega al presente en la edad que le han dado sus hitos.
        assert!(planet.map.iter().any(|t| matches!(t.structure,
            Some(Structure::Settlement(s)) if s.id == humano && s.age == CivilizationAge::Stone)));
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
        let perdidos = extinguir(&mut planet, &mut sim, &params, sexta)
            .expect("había animales")
            .porcentaje();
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
        planet.temperaturas_recientes.clear();
        planet.carbono_humano = Default::default();
        planet.marte = Default::default();
        planet.hitos = Default::default();
        planet.proyecciones.clear();
        planet.predicciones = Default::default();
        planet.poblaciones.clear();
        planet.senales_vistas.clear();
        let mut datos = rmp_serde::to_vec(&planet).unwrap();
        // Antes de las señales vistas había 24 campos; el último era poblaciones.
        assert_eq!(datos[..3], [0xdc, 0, 25]);
        assert_eq!(datos.pop(), Some(0x90)); // lista vacía de señales vistas
        datos[2] = 24;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert!(vieja.senales_vistas.is_empty());
        // Antes de las poblaciones había 23 campos; el último era predicciones.
        assert_eq!(datos.pop(), Some(0x90)); // lista vacía de poblaciones
        datos[2] = 23;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert!(vieja.poblaciones.is_empty());
        // Antes de las predicciones había 22 campos; el último era proyecciones.
        let cola = rmp_serde::to_vec(&predicciones::Predicciones::default()).unwrap();
        assert!(datos.ends_with(&cola));
        datos.truncate(datos.len() - cola.len());
        datos[2] = 22;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert_eq!(vieja.predicciones, predicciones::Predicciones::default());
        // Antes de las proyecciones había 21 campos; el último era corredores.
        assert_eq!(datos.pop(), Some(0x90)); // lista vacía de proyecciones
        datos[2] = 21;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert!(vieja.proyecciones.is_empty());
        // Antes de los corredores había 20 campos; el último era hitos.
        assert_eq!(datos.pop(), Some(0x90)); // lista vacía de corredores
        datos[2] = 20;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert!(vieja.corredores.is_empty());
        let cola = rmp_serde::to_vec(&super::super::edades::Hitos::default()).unwrap();
        assert!(datos.ends_with(&cola));
        let mut datos = datos[..datos.len() - cola.len()].to_vec();
        datos[2] = 19;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert_eq!(vieja.hitos, super::super::edades::Hitos::default());
        // Sin hitos quedan 19; el último, marte (antes de la fase 6 no estaba).
        let cola = rmp_serde::to_vec(&super::super::marte::Marte::default()).unwrap();
        assert!(datos.ends_with(&cola));
        let mut datos = datos[..datos.len() - cola.len()].to_vec();
        datos[2] = 18;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert_eq!(vieja.marte, super::super::marte::Marte::default());
        // Sin marte quedan 18; el último, carbono_humano (antes del PR 19 no estaba).
        let cola = rmp_serde::to_vec(&super::super::antropoceno::CarbonoHumano::default()).unwrap();
        assert!(datos.ends_with(&cola));
        let mut datos = datos[..datos.len() - cola.len()].to_vec();
        datos[2] = 17;
        let vieja: Planet = rmp_serde::from_slice(&datos).unwrap();
        assert!(vieja.carbono_humano.temp_preindustrial.is_none());
        // Sin carbono_humano quedan 17 campos; los cinco últimos son guardian ([0.0f32, []]),
        // linajes_ocultos ([]), linajes_al_dia (true), reloj (1) y temperaturas_recientes ([]).
        assert_eq!(datos[..3], [0xdc, 0, 17]);
        assert!(datos.ends_with(&[0x90, 0xc3, 0x01, 0x90]));
        let cuerpo = &datos[3..];
        let con_campos = |n: u8, quitar: usize| {
            let mut d = if n < 16 {
                vec![0x90 | n]
            } else {
                vec![0xdc, 0, n]
            };
            d.extend_from_slice(&cuerpo[..cuerpo.len() - quitar]);
            d
        };
        // Sin temperaturas recientes (partidas del PR 18 antes de guardarlas)
        let vieja: Planet = rmp_serde::from_slice(&con_campos(16, 1)).unwrap();
        assert!(vieja.temperaturas_recientes.is_empty());
        // Sin reloj (partidas hasta el PR 17): se convierte el ciclo por la fecha y se vacía la
        // historia de estadísticas, cuyas fechas dependían del reloj anterior
        let mut vieja: Planet = rmp_serde::from_slice(&con_campos(15, 2)).unwrap();
        assert_eq!(vieja.reloj, 0);
        vieja.cycles = 10_000; // el presente con el reloj anterior
        migrar_reloj(&mut vieja);
        assert_eq!(vieja.cycles, CICLO_PRESENTE);
        assert!(vieja.stat.history().is_empty());
        assert_eq!(vieja.reloj, RELOJ_ACTUAL);
        vieja.cycles = 5_000; // antes del Cuaternario no cambia
        vieja.reloj = 0;
        migrar_reloj(&mut vieja);
        assert_eq!(vieja.cycles, 5_000);
        // Sin linajes ocultos (partidas del PR 12 al 14)
        let mut datos = con_campos(13, 4);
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
        let humano = AnimalId::from(super::super::especies::HUMANO).unwrap();
        let mut edad_humana: Option<CivilizationAge> = None;
        // Tiempo de simulación por ciclo [ms]: total, máximo y ciclos, por tramos
        let mut tiempos = [(0.0f64, 0.0f64, 0u32); 4];
        while planet.cycles < hasta {
            let logros_antes = planet.marte.logros;
            let avisadas_antes = planet.hitos.avisadas;
            let t_ciclo = std::time::Instant::now();
            planet.advance(&mut sim, &params);
            let ms = t_ciclo.elapsed().as_secs_f64() * 1e3;
            let m_ahora = ma(planet.cycles);
            let tramo = if m_ahora < -2.6 {
                0
            } else if m_ahora < -0.0117 {
                1
            } else if m_ahora < 0.0 {
                2
            } else {
                3
            };
            tiempos[tramo].0 += ms;
            tiempos[tramo].1 = tiempos[tramo].1.max(ms);
            tiempos[tramo].2 += 1;
            sim.capitulos.clear();
            for r in planet.reports.iter().filter(|r| r.cycles == planet.cycles) {
                if matches!(
                    r.content,
                    ReportContent::EventLinajeCortado { .. }
                        | ReportContent::EventAnimalBorn { .. }
                        | ReportContent::EventSinCivilizacion { .. }
                        | ReportContent::EventProyeccion { .. }
                ) {
                    eprintln!("INFORME {:.2} Ma: {:?}", ma(planet.cycles), r.content);
                }
            }
            let edad_ahora = planet.civs.get(&humano).map(|c| c.most_advanced_age);
            if planet.hitos.avisadas != avisadas_antes
                || (edad_ahora == Some(CivilizationAge::Iron) && edad_humana != edad_ahora)
            {
                let umbral = params.sim.buried_carbon_energy_threshold;
                let carbon: Vec<Coords> = planet
                    .map
                    .iter_idx()
                    .filter(|&p| {
                        planet.map[p].biome.is_land() && planet.map[p].buried_carbon > umbral
                    })
                    .collect();
                let asent: Vec<(Coords, CivilizationAge)> = planet
                    .map
                    .iter_idx()
                    .filter_map(|p| match &planet.map[p].structure {
                        Some(Structure::Settlement(s)) if s.id == humano => Some((p, s.age)),
                        _ => None,
                    })
                    .collect();
                let (w, _) = planet.map.size();
                let dist = |a: Coords, b: Coords| {
                    let dx = (a.0 - b.0).abs();
                    dx.min(w as i32 - dx).max((a.1 - b.1).abs())
                };
                let maxedad = asent.iter().map(|a| a.1).max();
                let min_todos = asent
                    .iter()
                    .flat_map(|a| carbon.iter().map(move |c| dist(a.0, *c)))
                    .min();
                let min_avanz = asent
                    .iter()
                    .filter(|a| Some(a.1) == maxedad)
                    .flat_map(|a| carbon.iter().map(move |c| dist(a.0, *c)))
                    .min();
                eprintln!(
                    "DIAG carbón: {} casillas, asent {} ({:?} más avanzada: {}), dist mín todos {:?}, avanzados {:?}, enterrado máx {:.0}",
                    carbon.len(),
                    asent.len(),
                    maxedad,
                    asent.iter().filter(|a| Some(a.1) == maxedad).count(),
                    min_todos,
                    min_avanz,
                    planet
                        .map
                        .iter()
                        .filter(|t| t.biome.is_land())
                        .map(|t| t.buried_carbon)
                        .fold(0.0, f32::max),
                );
            }
            if planet.hitos.avisadas != avisadas_antes {
                eprintln!(
                    "AVISO EDAD DETENIDA {:06b} en {} ({:.0} años)",
                    planet.hitos.avisadas,
                    planet.cycles,
                    ma(planet.cycles) * 1e6
                );
            }
            if planet.marte.logros != logros_antes {
                eprintln!(
                    "LOGRO MARTE {:06b} en {} ({:.0} años)",
                    planet.marte.logros,
                    planet.cycles,
                    ma(planet.cycles) * 1e6
                );
            }
            let edad = planet.civs.get(&humano).map(|c| c.most_advanced_age);
            if edad != edad_humana {
                eprintln!(
                    "edad humana {:?} en {:.0} años (ciclo {}), T {:.1}",
                    edad,
                    ma(planet.cycles) * 1e6,
                    planet.cycles,
                    planet.stat.average_air_temp - KELVIN_CELSIUS
                );
                edad_humana = edad;
            }
            if planet.cycles % 5 == 0 || planet.cycles > 9_948 {
                let m = ma(planet.cycles);
                for t in planet.map.iter() {
                    for a in t.animal.iter().flatten() {
                        let v = vistas.entry(a.id.to_string()).or_insert((m, m));
                        v.1 = m;
                    }
                }
            }
            if planet.cycles > CICLO_PRESENTE - 80
                && planet.cycles % 5 == 0
                && let Some(c) = planet.civs.get(&humano)
            {
                let e = &c.total_energy_consumption;
                let total: f32 = e.iter().sum();
                eprintln!(
                    "civ {} ({:.0} años): pob {:.0}, asent {}, energía {:.3e}, fósil {:.0} %, nuclear {:.0} %, solar {:.0} %, emite {:.1} GtC/año (total {:.0}), limpia {:.2}, CO₂ {:.1} Pa, T {:.2}, calentamiento {:.2}",
                    planet.cycles,
                    ma(planet.cycles) * 1e6,
                    c.total_pop,
                    c.total_settlement.iter().sum::<u32>(),
                    total,
                    e[EnergySource::FossilFuel as usize] / total * 100.0,
                    e[EnergySource::Nuclear as usize] / total * 100.0,
                    e[EnergySource::SolarWind as usize] / total * 100.0,
                    planet.carbono_humano.emision_anual,
                    planet.carbono_humano.emitido,
                    planet.carbono_humano.limpia,
                    planet.atmo.partial_pressure(GasKind::CarbonDioxide) * 101325.0,
                    planet.stat.average_air_temp - KELVIN_CELSIUS,
                    super::super::antropoceno::calentamiento(&planet).unwrap_or(0.0),
                );
                let m = &planet.marte;
                eprintln!(
                    "marte {}: logros {:06b}, espacio {:.0} años (asent {}), base {:.0}, calor {:.1}, presión {:.1}, T {:.0}, agua {:.0} años, vida {:.2}, O₂ {:.3}",
                    planet.cycles,
                    m.logros,
                    m.anos_espacio,
                    c.total_settlement[CivilizationAge::EarlySpace as usize],
                    m.anos_base,
                    m.calor,
                    m.presion,
                    m.temperatura(),
                    m.anos_agua,
                    m.vida,
                    m.progreso_oxigeno(),
                );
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
        for (nombre, (total, max, n)) in [
            "antes del Cuaternario",
            "Pleistoceno",
            "Holoceno",
            "Antropoceno",
        ]
        .iter()
        .zip(tiempos)
        {
            eprintln!(
                "TIEMPO {nombre}: {:.2} ms/ciclo de media, {:.1} ms como mucho ({n} ciclos)",
                total / n.max(1) as f64,
                max
            );
        }
        eprintln!("{:?}", t0.elapsed());
    }
}
