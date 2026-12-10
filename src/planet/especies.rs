//! Aparición y final de las especies de La Tierra por fecha. Nadie las crea: cada especie surge
//! en su época desde su antepasado, como en el árbol de la vida real simplificado a las especies
//! del juego. Los linajes que se acabaron en la historia real (trilobites, amonites,
//! dinosaurios…) desaparecen en su fecha.
//!
//! El juego tiene una sola especie por linaje, y a veces la siguiente tarda millones de años en
//! llegar (de Morganucodon, −180 Ma, a los primeros primates, −66 Ma). En ese hueco el linaje sigue
//! vivo en especies parecidas que el mapa no muestra (`LinajeOculto`). Las extinciones también lo
//! golpean: si pierde todas sus poblaciones, se corta, y sus descendientes ya no aparecerán. Así
//! la línea que lleva a los humanos puede perderse, como podría haber pasado en la historia real.
//!
//! Fechas aproximadas de primera aparición y desaparición en el registro fósil.

use super::*;
use rand::seq::IndexedRandom;

pub struct Especie {
    pub id: &'static str,
    /// Primera aparición [Ma]
    pub desde: f64,
    /// Final del linaje [Ma], si se extinguió
    pub hasta: Option<f64>,
    /// Especie del juego de la que desciende. None: no hay antepasado en el juego y aparece donde
    /// puede vivir.
    pub antepasado: Option<&'static str>,
}

/// Linaje que sigue vivo sin especie visible en el mapa, hasta que aparezcan sus descendientes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinajeOculto {
    pub id: AnimalId,
    /// Poblaciones que le quedan. Cada extinción quita las que no sobreviven.
    pub poblaciones: u32,
}

pub const ESPECIES: &[Especie] = &[
    Especie {
        id: "jellyfish",
        desde: -560.0,
        hasta: None,
        antepasado: None,
    },
    Especie {
        id: "trilobites",
        desde: -521.0,
        hasta: Some(-252.0),
        antepasado: None,
    },
    Especie {
        id: "starfish",
        desde: -480.0,
        hasta: None,
        antepasado: None,
    },
    Especie {
        id: "shark",
        desde: -420.0,
        hasta: None,
        antepasado: None,
    },
    Especie {
        id: "amonites",
        desde: -409.0,
        hasta: Some(-66.0),
        antepasado: None,
    },
    Especie {
        id: "dunkleosteus",
        desde: -382.0,
        hasta: Some(-359.0),
        antepasado: None,
    },
    Especie {
        id: "ichthyostega",
        desde: -370.0,
        hasta: Some(-355.0),
        antepasado: None,
    },
    Especie {
        id: "octopus",
        desde: -330.0,
        hasta: None,
        antepasado: None,
    },
    Especie {
        id: "dimetrodon",
        desde: -295.0,
        hasta: Some(-272.0),
        antepasado: Some("ichthyostega"),
    },
    Especie {
        id: "lizard",
        desde: -240.0,
        hasta: None,
        antepasado: Some("ichthyostega"),
    },
    Especie {
        id: "crocodile",
        desde: -230.0,
        hasta: None,
        antepasado: Some("lizard"),
    },
    Especie {
        id: "morganucodon",
        desde: -205.0,
        hasta: Some(-180.0),
        antepasado: Some("dimetrodon"),
    },
    Especie {
        id: "crab",
        desde: -200.0,
        hasta: None,
        antepasado: None,
    },
    Especie {
        id: "allosaurus",
        desde: -155.0,
        hasta: Some(-145.0),
        antepasado: Some("crocodile"),
    },
    Especie {
        id: "ant",
        desde: -140.0,
        hasta: None,
        antepasado: None,
    },
    Especie {
        id: "hornet",
        desde: -100.0,
        hasta: None,
        antepasado: Some("ant"),
    },
    Especie {
        id: "stenonychosaurus",
        desde: -77.0,
        hasta: Some(-66.0),
        antepasado: Some("allosaurus"),
    },
    Especie {
        id: "primate",
        desde: -66.0,
        hasta: Some(-63.0),
        antepasado: Some("morganucodon"),
    },
    Especie {
        id: "antropoide",
        desde: -33.0,
        hasta: Some(-29.0),
        antepasado: Some("primate"),
    },
    Especie {
        id: "simio",
        desde: -23.0,
        hasta: Some(-15.0),
        antepasado: Some("antropoide"),
    },
    Especie {
        id: "raven",
        desde: -17.0,
        hasta: None,
        antepasado: Some("stenonychosaurus"),
    },
    Especie {
        id: "rat",
        desde: -15.0,
        hasta: None,
        antepasado: Some("morganucodon"),
    },
    Especie {
        id: "dolphin",
        desde: -11.0,
        hasta: None,
        antepasado: Some("morganucodon"),
    },
    Especie {
        id: "raccoon-dog",
        desde: -9.0,
        hasta: None,
        antepasado: Some("morganucodon"),
    },
    Especie {
        id: "elephant",
        desde: -7.0,
        hasta: None,
        antepasado: Some("morganucodon"),
    },
    Especie {
        id: "fox",
        desde: -7.0,
        hasta: None,
        antepasado: Some("raccoon-dog"),
    },
    Especie {
        id: "mamut",
        desde: -5.0,
        hasta: None,
        antepasado: Some("elephant"),
    },
    Especie {
        id: "australopithecus",
        desde: -4.2,
        hasta: Some(-1.9),
        antepasado: Some("simio"),
    },
    Especie {
        id: "homo-erectus",
        desde: -1.9,
        hasta: Some(-0.11),
        antepasado: Some("australopithecus"),
    },
    Especie {
        id: "humano",
        desde: -0.3,
        hasta: None,
        antepasado: Some("homo-erectus"),
    },
];

/// La especie que forma la civilización de La Tierra.
pub const HUMANO: &str = "humano";
/// Capacidad mínima (aire y temperatura) de una casilla para que los humanos funden allí su
/// civilización.
const CAPACIDAD_CIVILIZACION: f32 = 0.3;

/// Millones de años tras su fecha en los que una especie puede aparecer si aún no existe.
const VENTANA_APARICION: f64 = 5.0;
/// Casillas donde aparece una especie nueva.
const CASILLAS_APARICION: usize = 6;
/// Poblaciones con las que empieza un linaje oculto. Un linaje oculto es un grupo de muchas
/// especies (los sinápsidos tras Dimetrodon, los pequeños mamíferos del Mesozoico…), así que
/// aguanta mejor que una sola especie: con la Gran Mortandad (96 % de pérdida) se corta en
/// menos de 2 partidas de cada 100.
const MAX_POBLACIONES_OCULTAS: u32 = 100;
/// Distancia (en casillas) al antepasado a la que aparece una especie que desciende de él.
const DISTANCIA_ANTEPASADO: i32 = 2;
/// Capacidad mínima de una casilla para que aparezca allí una especie nueva.
const CAPACIDAD_APARICION: f32 = 0.3;

/// true si la especie es un antepasado de los humanos en el juego (o los humanos mismos). Su
/// línea no se corta: el juego trata de la vida que lleva hasta la civilización, y una partida
/// sin humanos se queda sin Antropoceno ni Marte. Las extinciones la golpean igual, pero siempre
/// sobrevive alguna población, como pasó en la historia real.
pub fn linea_humana(id: &str) -> bool {
    let mut actual = Some(HUMANO);
    while let Some(a) = actual {
        if a == id {
            return true;
        }
        actual = especie(a).and_then(|e| e.antepasado);
    }
    false
}

/// Poblaciones que quedan a un linaje tras perder cada una con probabilidad `perdida`. La línea
/// humana conserva al menos una.
fn supervivientes(id: AnimalId, antes: u32, perdida: f32, sim: &mut Sim) -> u32 {
    let quedan = (0..antes)
        .filter(|_| !sim.rng.random_bool(perdida.clamp(0.0, 1.0) as f64))
        .count() as u32;
    if linea_humana(id.as_str()) {
        quedan.max(1)
    } else {
        quedan
    }
}

pub fn especie(id: &str) -> Option<&'static Especie> {
    ESPECIES.iter().find(|e| e.id == id)
}

/// true si la especie puede existir en esta fecha. Las especies que no están en el calendario
/// (como tribrachidium, del Ediacárico) no aparecen en La Tierra.
pub fn en_su_epoca(id: &str, ma: f64) -> bool {
    especie(id).is_some_and(|e| ma >= e.desde && e.hasta.is_none_or(|h| ma < h))
}

/// Descendientes directos de una especie en el árbol del juego.
pub fn descendientes(id: &str) -> impl Iterator<Item = &'static Especie> + '_ {
    ESPECIES.iter().filter(move |e| e.antepasado == Some(id))
}

/// Especie en la que puede evolucionar un animal de La Tierra en esta fecha: uno de sus
/// descendientes directos que ya esté en su época.
pub fn evoluciona_a<R: Rng>(id: &str, ma: f64, rng: &mut R) -> Option<AnimalId> {
    let posibles: Vec<&Especie> = descendientes(id).filter(|e| en_su_epoca(e.id, ma)).collect();
    posibles.choose(rng).map(|e| AnimalId::from(e.id).unwrap())
}

fn en_el_mapa(planet: &Planet, id: AnimalId) -> bool {
    planet
        .map
        .iter()
        .any(|t| t.animal.iter().flatten().any(|a| a.id == id))
}

/// true si el linaje sigue vivo, en el mapa o en especies que no se ven.
pub fn linaje_vivo(planet: &Planet, id: AnimalId) -> bool {
    en_el_mapa(planet, id)
        || planet
            .linajes_ocultos
            .iter()
            .any(|l| l.id == id && l.poblaciones > 0)
}

/// Fecha [Ma] a partir de la cual un linaje oculto ya no hace falta: sus descendientes directos ya
/// no pueden aparecer.
fn fin_linaje_oculto(id: &str) -> f64 {
    descendientes(id)
        .map(|e| e.desde.max(geologia::MA_INICIO) + VENTANA_APARICION)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// Una extinción golpea también a los linajes ocultos: cada población sobrevive con probabilidad
/// 1 − pérdida. Los linajes que pierden todas sus poblaciones se cortan.
pub fn golpe_a_linajes_ocultos(planet: &mut Planet, sim: &mut Sim, perdida: f32) {
    let mut cortados = Vec::new();
    for l in planet.linajes_ocultos.iter_mut() {
        let antes = l.poblaciones;
        l.poblaciones = supervivientes(l.id, antes, perdida, sim);
        if antes > 0 && l.poblaciones == 0 {
            cortados.push(l.id);
        }
    }
    planet.linajes_ocultos.retain(|l| l.poblaciones > 0);
    for animal in cortados {
        planet
            .reports
            .append(planet.cycles, ReportContent::EventLinajeCortado { animal });
    }
}

/// Especies del mapa que aún tienen descendientes por llegar.
pub fn en_el_mapa_con_descendencia(planet: &Planet) -> Vec<AnimalId> {
    let ma = geologia::ma(planet.cycles);
    ESPECIES
        .iter()
        .filter(|e| {
            descendientes(e.id).any(|d| d.desde.max(geologia::MA_INICIO) + VENTANA_APARICION > ma)
        })
        .map(|e| AnimalId::from(e.id).unwrap())
        .filter(|&id| en_el_mapa(planet, id))
        .collect()
}

/// Una especie del juego representa a todo su grupo. Si una extinción borra del mapa a una
/// especie que aún tiene descendientes por llegar, su grupo no desaparece entero: sigue como
/// linaje oculto con las poblaciones que sobreviven al golpe, como los linajes ocultos.
pub fn rescatar_linajes(planet: &mut Planet, sim: &mut Sim, antes: &[AnimalId], perdida: f32) {
    for &id in antes {
        if linaje_vivo(planet, id) {
            continue;
        }
        // Ya decidido aquí: que no lo vuelva a rescatar `advance` en este ciclo.
        sim.con_descendencia.retain(|&x| x != id);
        let poblaciones = supervivientes(id, MAX_POBLACIONES_OCULTAS, perdida, sim);
        if poblaciones > 0 {
            planet.linajes_ocultos.push(LinajeOculto { id, poblaciones });
            planet.reports.append(
                planet.cycles,
                ReportContent::EventLinajeContinua { animal: id },
            );
        } else {
            planet.reports.append(
                planet.cycles,
                ReportContent::EventLinajeCortado { animal: id },
            );
        }
    }
}

/// Los humanos viven desde su origen en grupos con herramientas de piedra, fuego y lenguaje: son
/// la Edad de Piedra del juego. Cuando hay humanos y aún no tienen civilización, la forman en la
/// casilla donde son más numerosos, si allí pueden vivir. Si su civilización desaparece pero
/// quedan humanos, vuelve a formarse.
pub fn civilizacion_humana(planet: &mut Planet, params: &Params) {
    let id = AnimalId::from(HUMANO).unwrap();
    if planet.civs.contains_key(&id) {
        return;
    }
    let Some(attr) = params.animals.get(&id) else {
        return;
    };
    let size = attr.size as usize;
    let bonus = params.sim.civ_temp_bonus[CivilizationAge::Stone as usize];
    let mejor = planet
        .map
        .iter_idx()
        .filter(|&p| planet.map[p].structure.is_none() && planet.map[p].biome.is_land())
        // Solo donde hoy se puede vivir: las poblaciones de animales se actualizan cada pocos
        // ciclos y pueden quedar en casillas que ya no tienen aire o clima para ellas.
        .filter(|&p| {
            super::animal::calc_cap_by_atmo_temp(planet, p, attr, params, bonus)
                > CAPACIDAD_CIVILIZACION
        })
        .filter_map(|p| {
            planet.map[p].animal[size]
                .filter(|a| a.id == id)
                .map(|a| (p, a.n))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1));
    let Some((p, _)) = mejor else {
        return;
    };
    super::civ::civilize_animal(planet, params, p, id, false);
}

/// Partidas guardadas antes de los linajes ocultos: no los tienen, y sin ellos los descendientes
/// de una especie que ya se acabó no aparecerían nunca. Se reponen, con todas sus poblaciones,
/// los linajes que en su fecha seguirían ocultos, porque esas partidas no podían cortarlos.
pub fn reponer_linajes(planet: &mut Planet, ma: f64) {
    if planet.linajes_al_dia {
        return;
    }
    planet.linajes_al_dia = true;
    for e in ESPECIES {
        let Some(hasta) = e.hasta else { continue };
        let id = AnimalId::from(e.id).unwrap();
        if ma >= hasta && fin_linaje_oculto(e.id) > ma && !linaje_vivo(planet, id) {
            planet.linajes_ocultos.push(LinajeOculto {
                id,
                poblaciones: MAX_POBLACIONES_OCULTAS,
            });
        }
    }
}

pub fn advance(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    if !guardian::activo(planet) {
        return;
    }
    let ma = geologia::ma(planet.cycles);
    reponer_linajes(planet, ma);
    let ma_antes = geologia::ma(planet.cycles.saturating_sub(1));

    // Linajes que se acaban
    for e in ESPECIES {
        let Some(hasta) = e.hasta else { continue };
        if ma_antes < hasta && ma >= hasta {
            let id = AnimalId::from(e.id).unwrap();
            let mut habia = false;
            for tile in planet.map.iter_mut() {
                for a in tile.animal.iter_mut() {
                    if a.is_some_and(|a| a.id == id) {
                        *a = None;
                        habia = true;
                    }
                }
            }
            if !habia {
                continue;
            }
            // Si quedan descendientes por llegar, el linaje sigue en especies que no se ven.
            if fin_linaje_oculto(e.id) > ma {
                planet.linajes_ocultos.retain(|l| l.id != id);
                planet.linajes_ocultos.push(LinajeOculto {
                    id,
                    poblaciones: MAX_POBLACIONES_OCULTAS,
                });
                planet.reports.append(
                    planet.cycles,
                    ReportContent::EventLinajeContinua { animal: id },
                );
            } else {
                planet.reports.append(
                    planet.cycles,
                    ReportContent::EventLinajeExtinto { animal: id },
                );
            }
        }
    }

    // Linajes ocultos que ya no tienen descendientes por llegar
    planet
        .linajes_ocultos
        .retain(|l| fin_linaje_oculto(l.id.as_str()) > ma);

    // Una especie que desaparece del mapa sin extinción (por el clima o la competencia) antes de
    // que lleguen sus descendientes: su grupo sigue en otras especies, como pasó en la historia
    // real. Solo las extinciones pueden cortar un linaje.
    let anteriores = std::mem::take(&mut sim.con_descendencia);
    for id in anteriores {
        if !linaje_vivo(planet, id) && fin_linaje_oculto(id.as_str()) > ma {
            planet.linajes_ocultos.push(LinajeOculto {
                id,
                poblaciones: MAX_POBLACIONES_OCULTAS,
            });
        }
    }
    sim.con_descendencia = en_el_mapa_con_descendencia(planet);

    civilizacion_humana(planet, params);

    // Especies que aparecen desde su antepasado
    for e in ESPECIES {
        let inicio = e.desde.max(geologia::MA_INICIO);
        if ma < inicio || ma >= inicio + VENTANA_APARICION || !en_su_epoca(e.id, ma) {
            continue;
        }
        let id = AnimalId::from(e.id).unwrap();
        let Some(attr) = params.animals.get(&id) else {
            continue;
        };
        let size = attr.size as usize;
        if planet
            .map
            .iter()
            .any(|t| t.animal[size].is_some_and(|a| a.id == id))
        {
            continue;
        }
        // Dónde puede surgir: cerca de su antepasado si se ve en el mapa; en cualquier lugar si
        // su linaje sigue oculto; en ningún sitio si el linaje se cortó.
        let cerca: Option<Array2d<bool>> = match e.antepasado {
            None => None,
            Some(a) => {
                let a = AnimalId::from(a).unwrap();
                if en_el_mapa(planet, a) {
                    let mut cerca = Array2d::new(planet.map.size().0, planet.map.size().1, false);
                    for p in planet.map.iter_idx() {
                        if !planet.map[p].animal.iter().flatten().any(|x| x.id == a) {
                            continue;
                        }
                        for dy in -DISTANCIA_ANTEPASADO..=DISTANCIA_ANTEPASADO {
                            for dx in -DISTANCIA_ANTEPASADO..=DISTANCIA_ANTEPASADO {
                                if let Some(q) = sim.convert_p_cyclic(p + Coords::new(dx, dy)) {
                                    cerca[q] = true;
                                }
                            }
                        }
                    }
                    Some(cerca)
                } else if linaje_vivo(planet, a) {
                    None
                } else {
                    continue;
                }
            }
        };
        let mut candidatas: Vec<(Coords, f32)> = planet
            .map
            .iter_idx()
            .filter(|&p| planet.map[p].animal[size].is_none())
            .filter(|&p| cerca.as_ref().is_none_or(|c| c[p]))
            .map(|p| (p, super::animal::calc_cap(planet, p, attr, params)))
            .filter(|(_, cap)| *cap >= CAPACIDAD_APARICION)
            .collect();
        if candidatas.is_empty() && linea_humana(e.id) {
            // La línea humana no espera a un buen sitio: si una extinción o el clima han dejado
            // el mundo difícil durante su ventana, aparece donde mejor pueda vivir, aunque esté
            // lejos de su antepasado.
            candidatas = mejores_casillas(planet, params, attr);
        }
        if candidatas.is_empty() {
            continue;
        }
        let mut puestas = 0;
        while puestas < CASILLAS_APARICION && !candidatas.is_empty() {
            let i = sim.rng.random_range(0..candidatas.len());
            let (p, _) = candidatas.swap_remove(i);
            planet.map[p].animal[size] = Some(Animal {
                id,
                n: 0.1,
                evo_exp: 0.0,
            });
            if puestas == 0 {
                planet.reports.append(
                    planet.cycles,
                    ReportContent::EventAnimalBorn { animal: id, pos: p },
                );
            }
            puestas += 1;
        }
    }
}

/// Casillas libres donde la especie puede vivir algo, las mejores primero.
fn mejores_casillas(planet: &Planet, params: &Params, attr: &AnimalAttr) -> Vec<(Coords, f32)> {
    let size = attr.size as usize;
    let mut todas: Vec<(Coords, f32)> = planet
        .map
        .iter_idx()
        .filter(|&p| planet.map[p].animal[size].is_none())
        .map(|p| (p, super::animal::calc_cap(planet, p, attr, params)))
        .filter(|(_, cap)| *cap > 0.0)
        .collect();
    todas.sort_by(|a, b| b.1.total_cmp(&a.1));
    todas.truncate(CASILLAS_APARICION);
    todas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendario() {
        let params = crate::assets::params_de_prueba();
        for e in ESPECIES {
            assert!(
                params.animals.contains_key(&AnimalId::from(e.id).unwrap()),
                "{}",
                e.id
            );
            if let Some(h) = e.hasta {
                assert!(h > e.desde, "{}", e.id);
            }
        }
        assert!(en_su_epoca("trilobites", -400.0));
        assert!(!en_su_epoca("trilobites", -200.0));
        assert!(!en_su_epoca("tribrachidium", -400.0));
        assert!(!en_su_epoca("fox", -100.0));
    }

    #[test]
    fn arbol() {
        let params = crate::assets::params_de_prueba();
        for e in ESPECIES {
            if let Some(a) = e.antepasado {
                let a = especie(a).unwrap_or_else(|| panic!("antepasado de {}", e.id));
                assert!(
                    a.desde < e.desde,
                    "{} antes que su antepasado {}",
                    e.id,
                    a.id
                );
                // Comparten medio: tierra o mar (Ichthyostega vive en los dos)
                let attr = |id: &str| &params.animals[&AnimalId::from(id).unwrap()];
                let tierra = |id: &str| {
                    attr(id).habitat.match_biome(Biome::TropicalRainforest)
                        || attr(id).habitat.match_biome(Biome::TemperateForest)
                };
                let mar = |id: &str| attr(id).habitat.match_biome(Biome::Ocean);
                assert!(
                    (tierra(a.id) && tierra(e.id)) || (mar(a.id) && mar(e.id)),
                    "{}",
                    e.id
                );
            }
        }
        // La línea de los humanos llega hasta Ichthyostega, el primer vertebrado de tierra.
        let mut linea = vec!["humano"];
        while let Some(a) = especie(linea.last().unwrap()).unwrap().antepasado {
            linea.push(a);
        }
        assert_eq!(
            linea,
            [
                "humano",
                "homo-erectus",
                "australopithecus",
                "simio",
                "antropoide",
                "primate",
                "morganucodon",
                "dimetrodon",
                "ichthyostega"
            ]
        );
        // Solo los humanos pueden civilizarse entre las especies nuevas.
        for id in [
            "primate",
            "antropoide",
            "simio",
            "australopithecus",
            "homo-erectus",
        ] {
            assert_eq!(params.animals[&AnimalId::from(id).unwrap()].civ_prob, 0.0);
        }
        let mut rng = rand::rng();
        assert_eq!(
            evoluciona_a("morganucodon", -65.0, &mut rng).map(|a| a.to_string()),
            Some("primate".to_string())
        );
        assert_eq!(evoluciona_a("morganucodon", -100.0, &mut rng), None);
    }

    /// Solo los humanos forman civilización en La Tierra, y la forman al aparecer.
    #[test]
    fn civilizacion_de_los_humanos() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let humano = AnimalId::from(HUMANO).unwrap();
        let zorro = AnimalId::from("fox").unwrap();
        let tierra: Vec<Coords> = planet
            .map
            .iter_idx()
            .filter(|&p| planet.map[p].biome.is_land())
            .take(2)
            .collect();
        let size = params.animals[&humano].size as usize;
        planet.map[tierra[0]].animal[size] = Some(Animal {
            id: zorro,
            n: 1.0,
            evo_exp: 0.0,
        });
        civilizacion_humana(&mut planet, &params);
        assert!(planet.civs.is_empty(), "sin humanos no hay civilización");
        planet.map[tierra[1]].animal[size] = Some(Animal {
            id: humano,
            n: 1.0,
            evo_exp: 0.0,
        });
        // Donde hace un frío que no pueden soportar, no la forman
        planet.map[tierra[1]].temp = 200.0;
        civilizacion_humana(&mut planet, &params);
        assert!(planet.civs.is_empty());
        // Con clima templado y aire respirable, sí
        planet.map[tierra[1]].temp = 293.0;
        let (lo, hi) = params.sim.livable_oxygen_range[size];
        let o2 = planet.atmo.partial_pressure(GasKind::Oxygen);
        let masa = planet.atmo.mass(GasKind::Oxygen);
        planet
            .atmo
            .set_mass(GasKind::Oxygen, masa * (lo + hi) / 2.0 / o2);
        let mut sim = Sim::new(&planet, &params);
        super::super::atmo::sim_atmosphere(&mut planet, &mut sim, &params);
        civilizacion_humana(&mut planet, &params);
        assert!(planet.civs.contains_key(&humano));
        assert_eq!(planet.civs.len(), 1);
        // Solo una vez
        civilizacion_humana(&mut planet, &params);
        let asentamientos = planet
            .map
            .iter()
            .filter(|t| matches!(t.structure, Some(Structure::Settlement(_))))
            .count();
        assert_eq!(asentamientos, 1);
    }

    /// Antepasados de los humanos en el juego.
    #[test]
    fn linea_de_los_humanos() {
        for id in [
            "humano",
            "homo-erectus",
            "australopithecus",
            "simio",
            "antropoide",
            "primate",
            "morganucodon",
            "dimetrodon",
            "ichthyostega",
        ] {
            assert!(linea_humana(id), "{id}");
        }
        for id in [
            "rat",
            "elephant",
            "lizard",
            "allosaurus",
            "shark",
            "jellyfish",
        ] {
            assert!(!linea_humana(id), "{id}");
        }
    }

    /// Un linaje sin especie visible sigue vivo hasta que aparecen sus descendientes, y una
    /// extinción puede cortarlo, salvo la línea humana.
    #[test]
    fn linajes_ocultos() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        let morganucodon = AnimalId::from("morganucodon").unwrap();
        let primate = AnimalId::from("primate").unwrap();
        let size = params.animals[&morganucodon].size as usize;

        // Morganucodon en toda la tierra, justo antes de su final
        for tile in planet.map.iter_mut() {
            for a in tile.animal.iter_mut() {
                *a = None;
            }
            if tile.biome.is_land() {
                tile.animal[size] = Some(Animal {
                    id: morganucodon,
                    n: 0.5,
                    evo_exp: 0.0,
                });
            }
        }
        // Una extinción que la borra del mapa antes de su final deja el linaje oculto.
        let mut borrada = planet.clone();
        borrada.cycles = geologia::ciclo_de(-201.0);
        let antes = en_el_mapa_con_descendencia(&borrada);
        assert!(antes.contains(&morganucodon));
        for tile in borrada.map.iter_mut() {
            tile.animal[size] = None;
        }
        rescatar_linajes(&mut borrada, &mut sim, &antes, 0.5);
        assert!(linaje_vivo(&borrada, morganucodon));
        let mut borrada = planet.clone();
        for tile in borrada.map.iter_mut() {
            tile.animal[size] = None;
        }
        // Una pérdida total no corta la línea humana: le queda una población.
        rescatar_linajes(&mut borrada, &mut sim, &antes, 1.0);
        assert!(linaje_vivo(&borrada, morganucodon));
        assert_eq!(borrada.linajes_ocultos.last().unwrap().poblaciones, 1);

        planet.cycles = geologia::ciclo_de(-180.0) - 1;
        planet.cycles += 1;
        advance(&mut planet, &mut sim, &params);
        assert!(!en_el_mapa(&planet, morganucodon));
        assert!(linaje_vivo(&planet, morganucodon));
        assert_eq!(
            planet.linajes_ocultos[0].poblaciones,
            MAX_POBLACIONES_OCULTAS
        );

        // Sobrevive a un golpe pequeño y no a uno total
        let mut copia = planet.clone();
        golpe_a_linajes_ocultos(&mut copia, &mut sim, 0.0);
        assert!(linaje_vivo(&copia, morganucodon));
        golpe_a_linajes_ocultos(&mut copia, &mut sim, 1.0);
        assert!(linaje_vivo(&copia, morganucodon));
        // Un linaje que no lleva a los humanos sí se corta.
        let allosaurus = AnimalId::from("allosaurus").unwrap();
        copia.linajes_ocultos.push(LinajeOculto {
            id: allosaurus,
            poblaciones: MAX_POBLACIONES_OCULTAS,
        });
        golpe_a_linajes_ocultos(&mut copia, &mut sim, 1.0);
        assert!(!linaje_vivo(&copia, allosaurus));

        // Con el linaje vivo, los primates aparecen en su época si pueden vivir en alguna
        // casilla, aunque ninguna sea buena: son la línea humana.
        planet.cycles = geologia::ciclo_de(-66.0);
        let mut aparece = false;
        for p in planet.map.iter_idx() {
            if planet.map[p].biome.is_land()
                && super::super::animal::calc_cap(&planet, p, &params.animals[&primate], &params)
                    > 0.0
            {
                aparece = true;
            }
        }
        advance(&mut planet, &mut sim, &params);
        assert_eq!(en_el_mapa(&planet, primate), aparece);

        // Una partida guardada antes de los linajes ocultos los recupera al seguir jugando.
        let mut vieja = planet.clone();
        vieja.linajes_ocultos.clear();
        vieja.linajes_al_dia = false;
        reponer_linajes(&mut vieja, -100.0);
        assert!(linaje_vivo(&vieja, morganucodon));
        assert!(vieja.linajes_al_dia);
        // Una partida nueva no repone lo que una extinción cortó.
        let mut nueva = planet.clone();
        nueva.linajes_ocultos.clear();
        reponer_linajes(&mut nueva, -100.0);
        assert!(nueva.linajes_ocultos.is_empty());

        // Con el linaje cortado, no.
        let mut cortado = planet.clone();
        for tile in cortado.map.iter_mut() {
            for a in tile.animal.iter_mut() {
                *a = None;
            }
        }
        cortado.linajes_ocultos.clear();
        cortado.cycles += 1;
        advance(&mut cortado, &mut sim, &params);
        assert!(!en_el_mapa(&cortado, primate));
    }
}
