//! Diagnóstico de solo lectura: desglosa los mismos factores que usa el motor.
use super::{animal, geologia, guardian, sim::CoordsConverter, *};
use geom::{Coords, Direction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Factor {
    Calor,
    Frio,
    Oxigeno,
    Bioma,
    Biomasa,
    Fertilidad,
    Asentamiento,
}

pub(crate) struct Riesgo {
    pub aptitud: f32,
    pub limites: Vec<Factor>,
    pub destino: Option<(Coords, f32)>,
}

pub(crate) fn disponible(planet: &Planet) -> bool {
    guardian::activo(planet) && geologia::en_antropoceno(planet.cycles)
}

pub(crate) fn diagnosticar(
    planet: &Planet,
    p: Coords,
    id: AnimalId,
    params: &Params,
) -> Option<Riesgo> {
    if !disponible(planet) {
        return None;
    }
    let attr = params.animals.get(&id)?;
    let tile = &planet.map[p];
    if !tile.animal[attr.size as usize].is_some_and(|a| a.id == id) {
        return None;
    }
    let aptitud = animal::calc_cap(planet, p, attr, params);
    let terrestre = tile.biome.is_land();
    let (temp, oxigeno) = animal::factores_atmo_temp(planet, p, attr, params, 0.0);
    let (recursos, asentamiento) = animal::factores_habitat(planet, p, attr, params);
    let bioma = attr.habitat.match_biome(tile.biome);
    let mut limites = Vec::new();
    if temp < 1.0 {
        // En ambos extremos la aptitud cae antes de salir del rango nominal.
        let punto_medio = (attr.temp.0 + attr.temp.1) / 2.0;
        limites.push(if tile.temp > punto_medio {
            Factor::Calor
        } else {
            Factor::Frio
        });
    }
    if oxigeno < 1.0 {
        limites.push(Factor::Oxigeno);
    }
    if !bioma {
        limites.push(Factor::Bioma);
    } else if recursos < 1.0 {
        limites.push(if terrestre {
            Factor::Biomasa
        } else {
            Factor::Fertilidad
        });
    }
    if asentamiento < 1.0 {
        limites.push(Factor::Asentamiento);
    }

    let conv = CoordsConverter::new(planet);
    let destino = Direction::EIGHT_DIRS
        .into_iter()
        .filter_map(|d| conv.conv(p + d.as_coords()))
        .filter(|&q| q != p && planet.map[q].biome.is_land() == terrestre)
        .filter(|&q| planet.map[q].animal[attr.size as usize].is_none())
        .map(|q| (q, animal::calc_cap(planet, q, attr, params)))
        .filter(|&(_, cap)| cap > aptitud && cap > params.sim.animal_extinction_threshold)
        .max_by(|a, b| a.1.total_cmp(&b.1));

    Some(Riesgo {
        aptitud,
        limites,
        destino,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tierra_de_prueba() -> (Planet, Params, AnimalId, Coords, Coords, Coords) {
        let params = crate::assets::params_de_prueba();
        let mut start = start_planet_to_start_params(deriva::PLANETA_TIERRA, &params);
        let (w, h) = start.size;
        start.height_map = deriva::mapa_altura(0.0, w, h);
        start.basics.name = "Mapa de riesgo de prueba".into();
        let mut planet = Planet::new(&start, &params);
        planet.cycles = geologia::CICLO_PRESENTE;
        let id = AnimalId::from("fox").unwrap();
        let attr = &params.animals[&id];
        let (lo, hi) = params.sim.livable_oxygen_range[attr.size as usize];
        start.atmo.insert(GasKind::Oxygen, f64::from((lo + hi) / 2.0));
        planet.atmo = Atmosphere::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        atmo::sim_atmosphere(&mut planet, &mut sim, &params);
        // Mapa terrestre del presente, con presiones controladas solo en tres casillas.
        let calor = planet
            .map
            .iter_idx()
            .filter(|&p| {
                (0..3).all(|dx| {
                    p.0 + dx < w as i32 && planet.map[Coords(p.0 + dx, p.1)].biome.is_land()
                })
            })
            .min_by_key(|p| (p.0 - w as i32 / 2).abs() + (p.1 - h as i32 / 2).abs())
            .unwrap();
        let destino = Coords(calor.0 + 1, calor.1);
        let habitat = Coords(calor.0 + 2, calor.1);
        let ideal = (attr.temp.0 + attr.temp.1) / 2.0;
        for q in planet.map.iter_idx().collect::<Vec<_>>() {
            let tile = &mut planet.map[q];
            tile.animal.fill(None);
            tile.structure = None;
            if tile.biome.is_land() {
                tile.temp = attr.temp.1 + 8.0;
            }
        }
        for q in [calor, destino, habitat] {
            let tile = &mut planet.map[q];
            tile.biome = Biome::TemperateForest;
            tile.temp = ideal;
            tile.biomass = params.sim.animal_cap_max_biomass;
        }
        planet.map[calor].temp = attr.temp.1 + 2.0;
        planet.map[habitat].biomass *= 0.3;
        let animal = Some(Animal {
            id,
            n: 0.5,
            evo_exp: 0.0,
        });
        planet.map[calor].animal[attr.size as usize] = animal;
        planet.map[habitat].animal[attr.size as usize] = animal;
        (planet, params, id, calor, habitat, destino)
    }

    #[test]
    fn distingue_calor_y_habitat_en_la_tierra_y_no_inventa_presion_humana() {
        let (mut planet, params, id, calor, habitat, destino) = tierra_de_prueba();
        let antes = rmp_serde::to_vec(&planet).unwrap();
        assert!(planet.civs.is_empty());
        for (p, causa) in [(calor, Factor::Calor), (habitat, Factor::Biomasa)] {
            let r = diagnosticar(&planet, p, id, &params).unwrap();
            assert_eq!(r.limites, [causa]);
            assert_eq!(
                r.aptitud,
                animal::calc_cap(&planet, p, &params.animals[&id], &params)
            );
            assert_eq!(r.destino, Some((destino, 1.0)));
        }
        assert_eq!(rmp_serde::to_vec(&planet).unwrap(), antes);
        assert!(diagnosticar(&planet, destino, id, &params).is_none());
        planet.cycles = geologia::CICLO_PRESENTE - 1;
        assert!(diagnosticar(&planet, calor, id, &params).is_none());
        planet.cycles = geologia::CICLO_FIN_ANTROPOCENO;
        assert!(diagnosticar(&planet, calor, id, &params).is_none());
    }

    #[test]
    fn distingue_calor_y_frio_dentro_del_rango_nominal() {
        let (mut planet, params, id, p, _, _) = tierra_de_prueba();
        let attr = &params.animals[&id];
        let (min, max) = attr.temp;
        let mitad_transicion = (max - min) / 10.0;

        for (t, causa) in [
            (max - mitad_transicion, Factor::Calor),
            (min + mitad_transicion, Factor::Frio),
        ] {
            planet.map[p].temp = t;
            let riesgo = diagnosticar(&planet, p, id, &params).unwrap();
            assert_eq!(riesgo.limites, [causa]);
            assert!((riesgo.aptitud - 0.75).abs() < 1e-4);
        }

        planet.map[p].temp = (min + max) / 2.0;
        assert!(
            diagnosticar(&planet, p, id, &params)
                .unwrap()
                .limites
                .is_empty()
        );
    }

    #[test]
    fn no_recomienda_una_casilla_ocupada_ni_cruzar_el_mar() {
        let (mut planet, params, id, calor, _, destino) = tierra_de_prueba();
        let slot = params.animals[&id].size as usize;
        planet.map[destino].animal[slot] = planet.map[calor].animal[slot];
        assert!(
            diagnosticar(&planet, calor, id, &params)
                .unwrap()
                .destino
                .is_none()
        );
        planet.map[destino].animal[slot] = None;
        planet.map[destino].biome = Biome::Ocean;
        assert!(
            diagnosticar(&planet, calor, id, &params)
                .unwrap()
                .destino
                .is_none()
        );
    }

    #[test]
    fn informa_del_asentamiento_solo_si_limita_la_poblacion() {
        let (mut planet, params, id, _, habitat, _) = tierra_de_prueba();
        let previo = diagnosticar(&planet, habitat, id, &params).unwrap().aptitud;
        planet.map[habitat].structure = Some(Structure::Settlement(Settlement::default()));
        let r = diagnosticar(&planet, habitat, id, &params).unwrap();
        assert_eq!(r.limites, [Factor::Biomasa, Factor::Asentamiento]);
        assert_eq!(r.aptitud, previo * params.animals[&id].settlement_effect);
    }
}
