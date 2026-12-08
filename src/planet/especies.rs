//! Aparición y final de las especies de La Tierra por fecha. Nadie las crea: cada especie surge
//! en su época, por evolución desde un antepasado cercano o, si el árbol simplificado del juego no
//! tiene ese antepasado vivo, apareciendo donde puede vivir. Los linajes que se acabaron en la
//! historia real (trilobites, amonites, dinosaurios…) desaparecen en su fecha.
//!
//! Fechas aproximadas de primera aparición y desaparición en el registro fósil.

use super::*;

pub struct Especie {
    pub id: &'static str,
    /// Primera aparición [Ma]
    pub desde: f64,
    /// Final del linaje [Ma], si se extinguió
    pub hasta: Option<f64>,
}

pub const ESPECIES: &[Especie] = &[
    Especie {
        id: "jellyfish",
        desde: -560.0,
        hasta: None,
    },
    Especie {
        id: "trilobites",
        desde: -521.0,
        hasta: Some(-252.0),
    },
    Especie {
        id: "starfish",
        desde: -480.0,
        hasta: None,
    },
    Especie {
        id: "shark",
        desde: -420.0,
        hasta: None,
    },
    Especie {
        id: "amonites",
        desde: -409.0,
        hasta: Some(-66.0),
    },
    Especie {
        id: "dunkleosteus",
        desde: -382.0,
        hasta: Some(-359.0),
    },
    Especie {
        id: "ichthyostega",
        desde: -370.0,
        hasta: Some(-355.0),
    },
    Especie {
        id: "octopus",
        desde: -330.0,
        hasta: None,
    },
    Especie {
        id: "dimetrodon",
        desde: -295.0,
        hasta: Some(-272.0),
    },
    Especie {
        id: "lizard",
        desde: -240.0,
        hasta: None,
    },
    Especie {
        id: "crocodile",
        desde: -230.0,
        hasta: None,
    },
    Especie {
        id: "morganucodon",
        desde: -205.0,
        hasta: Some(-180.0),
    },
    Especie {
        id: "crab",
        desde: -200.0,
        hasta: None,
    },
    Especie {
        id: "allosaurus",
        desde: -155.0,
        hasta: Some(-145.0),
    },
    Especie {
        id: "ant",
        desde: -140.0,
        hasta: None,
    },
    Especie {
        id: "hornet",
        desde: -100.0,
        hasta: None,
    },
    Especie {
        id: "stenonychosaurus",
        desde: -77.0,
        hasta: Some(-66.0),
    },
    Especie {
        id: "raven",
        desde: -17.0,
        hasta: None,
    },
    Especie {
        id: "rat",
        desde: -15.0,
        hasta: None,
    },
    Especie {
        id: "dolphin",
        desde: -11.0,
        hasta: None,
    },
    Especie {
        id: "raccoon-dog",
        desde: -9.0,
        hasta: None,
    },
    Especie {
        id: "elephant",
        desde: -7.0,
        hasta: None,
    },
    Especie {
        id: "fox",
        desde: -7.0,
        hasta: None,
    },
    Especie {
        id: "mamut",
        desde: -5.0,
        hasta: None,
    },
];

/// Millones de años tras su fecha en los que una especie puede aparecer si aún no existe.
const VENTANA_APARICION: f64 = 5.0;
/// Casillas donde aparece una especie nueva.
const CASILLAS_APARICION: usize = 6;

pub fn especie(id: &str) -> Option<&'static Especie> {
    ESPECIES.iter().find(|e| e.id == id)
}

/// true si la especie puede existir en esta fecha. Las especies que no están en el calendario
/// (como tribrachidium, del Ediacárico) no aparecen en La Tierra.
pub fn en_su_epoca(id: &str, ma: f64) -> bool {
    especie(id).is_some_and(|e| ma >= e.desde && e.hasta.is_none_or(|h| ma < h))
}

pub fn advance(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    if !guardian::activo(planet) {
        return;
    }
    let ma = geologia::ma(planet.cycles);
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
            if habia {
                planet.reports.append(
                    planet.cycles,
                    ReportContent::EventLinajeExtinto { animal: id },
                );
            }
        }
    }

    // Especies que aparecen (cada 10 ciclos basta)
    if planet.cycles % 10 != 0 {
        return;
    }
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
        let existe = planet
            .map
            .iter()
            .any(|t| t.animal[size].is_some_and(|a| a.id == id));
        if existe {
            continue;
        }
        let mut candidatas: Vec<(Coords, f32)> = planet
            .map
            .iter_idx()
            .filter(|&p| planet.map[p].animal[size].is_none())
            .map(|p| (p, super::animal::calc_cap(planet, p, attr, params)))
            .filter(|(_, cap)| *cap >= 0.3)
            .collect();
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
}
