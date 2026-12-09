//! Corredores experimentales: sesgan el movimiento, no el daño de la extinción.
use super::{animal, riesgo_antropoceno, sim::CoordsConverter, *};
use geom::{Coords, Direction};
use rand::Rng;

pub(crate) const COSTE: u16 = 15;
const DURACION: u64 = 80;
const MAXIMOS: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Corredor {
    origen: Coords,
    pub destino: Coords,
    id: AnimalId,
    pub hasta: u64,
}

pub(crate) fn activo(planet: &Planet, origen: Coords, id: AnimalId) -> Option<Corredor> {
    planet
        .corredores
        .iter()
        .copied()
        .find(|c| c.origen == origen && c.id == id && c.hasta > planet.cycles)
}

fn adyacente(planet: &Planet, origen: Coords, destino: Coords) -> bool {
    let conv = CoordsConverter::new(planet);
    conv.conv(origen) == Some(origen)
        && destino != origen
        && Direction::EIGHT_DIRS
            .into_iter()
            .any(|d| conv.conv(origen + d.as_coords()) == Some(destino))
}

fn destino_adecuado(
    planet: &Planet,
    params: &Params,
    origen: Coords,
    destino: Coords,
    id: AnimalId,
) -> Option<AnimalSize> {
    if !adyacente(planet, origen, destino) {
        return None;
    }
    let attr = params.animals.get(&id)?;
    let a = &planet.map[origen];
    let b = &planet.map[destino];
    if !a.animal[attr.size as usize].is_some_and(|p| p.id == id)
        || b.animal[attr.size as usize].is_some()
        || a.biome.is_land() != b.biome.is_land()
    {
        return None;
    }
    let cap = animal::calc_cap(planet, destino, attr, params);
    (cap > params.sim.animal_extinction_threshold
        && cap > animal::calc_cap(planet, origen, attr, params))
    .then_some(attr.size)
}

pub(crate) fn puede_abrir(
    planet: &Planet,
    params: &Params,
    origen: Coords,
    destino: Coords,
    id: AnimalId,
) -> bool {
    riesgo_antropoceno::disponible(planet)
        && planet.guardian.energia >= COSTE as f32
        && planet
            .corredores
            .iter()
            .filter(|c| c.hasta > planet.cycles)
            .count()
            < MAXIMOS
        && activo(planet, origen, id).is_none()
        && destino_adecuado(planet, params, origen, destino, id).is_some()
}

pub(crate) fn abrir(
    planet: &mut Planet,
    params: &Params,
    origen: Coords,
    destino: Coords,
    id: AnimalId,
) -> bool {
    if !puede_abrir(planet, params, origen, destino, id) {
        return false;
    }
    planet.guardian.energia -= COSTE as f32;
    planet.corredores.push(Corredor {
        origen,
        destino,
        id,
        hasta: planet.cycles.saturating_add(DURACION),
    });
    true
}

/// Solo desde el tick animal. Mantiene su probabilidad de intentar moverse, pero un
/// corredor válido da preferencia al destino conectado. No crea ni divide población.
pub(super) fn mover(
    planet: &mut Planet,
    sim: &mut Sim,
    params: &Params,
) -> Vec<(Coords, AnimalSize)> {
    if planet.corredores.is_empty()
        || !riesgo_antropoceno::disponible(planet)
        || planet.cycles % params.sim.animal_sim_interval as u64 != 0
    {
        return Vec::new();
    }

    // Se eligen candidatos antes de mover: una llegada no puede abrir una segunda
    // ruta, ni se puede aprovechar un destino recién vaciado en este mismo tick.
    let candidatos: Vec<_> = planet
        .corredores
        .iter()
        .filter(|c| c.hasta > planet.cycles)
        .filter_map(|c| {
            destino_adecuado(planet, params, c.origen, c.destino, c.id).map(|size| (*c, size))
        })
        .collect();
    let mut llegadas = Vec::new();
    for (c, size) in candidatos {
        if llegadas.contains(&(c.origen, size))
            || destino_adecuado(planet, params, c.origen, c.destino, c.id).is_none()
            || !sim
                .rng
                .random_bool(params.sim.animal_move_weight.clamp(0.0, 1.0))
        {
            continue;
        }
        let poblacion = planet.map[c.origen].animal[size as usize].take();
        planet.map[c.destino].animal[size as usize] = poblacion;
        llegadas.push((c.destino, size));
    }
    llegadas
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::SmallRng};

    const ORIGEN: Coords = Coords(67, 32);
    const DESTINO: Coords = Coords(68, 32);
    const CENTRO_REFUGIO: Coords = Coords(70, 32);

    fn preparar() -> (Planet, Params, AnimalId, u64) {
        let mut params = crate::assets::params_de_prueba();
        let mut start = start_planet_to_start_params(deriva::PLANETA_TIERRA, &params);
        let id = AnimalId::from("fox").unwrap();
        let attr = &params.animals[&id];
        let (lo, hi) = params.sim.livable_oxygen_range[attr.size as usize];
        start.atmo.insert(GasKind::Oxygen, f64::from((lo + hi) / 2.0));
        let mut p = Planet::new(&start, &params);
        p.atmo = Atmosphere::new(&start, &params);
        let mut sim = Sim::new(&p, &params);
        atmo::sim_atmosphere(&mut p, &mut sim, &params);
        let extincion = geologia::ciclo_de(geologia::extincion("sexta").unwrap().ma);
        p.cycles = extincion - geologia::CICLOS_AVISO_EXTINCION - 1;
        p.guardian.energia = guardian::ENERGIA_MAX;
        for tile in p.map.iter_mut() {
            tile.animal.fill(None);
        }
        let ideal = (attr.temp.0 + attr.temp.1) / 2.0;
        for q in [ORIGEN, DESTINO, CENTRO_REFUGIO] {
            p.map[q].biome = Biome::TemperateForest;
            p.map[q].biomass = params.sim.animal_cap_max_biomass;
            p.map[q].temp = ideal;
        }
        p.map[ORIGEN].temp = attr.temp.1 + 2.0;
        p.map[ORIGEN].animal[attr.size as usize] = Some(Animal {
            id,
            n: 0.5,
            evo_exp: 0.0,
        });
        // Una oportunidad cierta aísla el mecanismo en la prueba. En producción
        // se usa la frecuencia y probabilidad normales, sin garantizar la llegada.
        params.sim.animal_move_weight = 1.0;
        (p, params, id, extincion)
    }

    #[test]
    fn cuatro_tratamientos_del_aviso_a_la_extincion_miden_proteccion_no_suerte() {
        let (base, params, id, evento) = preparar();
        let size = params.animals[&id].size;
        let slot = size as usize;
        for (refugio, corredor, expuesta, golpe) in [
            (false, false, ORIGEN, 1.0),
            (true, false, ORIGEN, 1.0),
            (false, true, DESTINO, 1.0),
            (true, true, DESTINO, guardian::GOLPE_EN_REFUGIO),
        ] {
            let mut p = base.clone();
            let mut sim = Sim::new(&p, &params);
            sim.rng = SmallRng::seed_from_u64(42);
            if refugio {
                assert!(p.guardian_actuar(
                    guardian::AccionGuardian::Bosque,
                    CENTRO_REFUGIO,
                    &mut sim,
                    &params
                ));
            }
            if corredor {
                assert!(abrir(&mut p, &params, ORIGEN, DESTINO, id));
                assert!(p.map[ORIGEN].animal[slot].is_some());
            }
            let mut llegada = None;
            while p.cycles < evento {
                p.cycles += 1;
                // Igual orden que Planet::advance. Se mantienen constantes las
                // condiciones de la casilla para aislar el golpe y el corredor.
                if p.cycles == evento {
                    assert_eq!(guardian::golpe_por_casilla(&p)[expuesta], golpe);
                    assert_eq!(p.map[expuesta].animal[slot].unwrap().n, 0.5);
                }
                geologia::advance(&mut p, &mut sim, &params);
                guardian::advance(&mut p);
                if mover(&mut p, &mut sim, &params).contains(&(DESTINO, size)) {
                    assert!(llegada.replace(p.cycles).is_none());
                }
            }
            assert_eq!(llegada.is_some(), corredor);
            assert!(llegada.is_none_or(|c| c < evento));
            assert!(
                p.reports.iter().any(
                    |r| matches!(&r.content,ReportContent::EventExtincion{id,..} if id=="sexta")
                )
            );
            eprintln!("refugio={refugio} corredor={corredor} llegada={llegada:?} golpe={golpe}");
        }
    }

    #[test]
    fn la_actualizacion_animal_no_vuelve_a_mover_la_llegada() {
        let (mut p, params, id, _) = preparar();
        let size = params.animals[&id].size;
        let slot = size as usize;
        assert!(abrir(&mut p, &params, ORIGEN, DESTINO, id));
        let intervalo = params.sim.animal_sim_interval as u64;
        p.cycles = p.cycles.div_ceil(intervalo) * intervalo;
        let mut sim = Sim::new(&p, &params);
        animal::sim_animal(&mut p, &mut sim, &params);
        assert!(p.map[ORIGEN].animal[slot].is_none());
        assert_eq!(p.map[DESTINO].animal[slot].unwrap().n, 0.5);
        assert_eq!(p.stat.animals[&id], 0.5);
    }

    #[test]
    fn prefiere_refugio_solo_durante_el_aviso_y_preserva_mejores_salidas() {
        let (mut p, params, _, golpe) = preparar();
        let aviso = golpe - geologia::CICLOS_AVISO_EXTINCION;
        let mut sim = Sim::new(&p, &params);
        assert!(p.guardian_actuar(
            guardian::AccionGuardian::Bosque,
            CENTRO_REFUGIO,
            &mut sim,
            &params
        ));
        for (ciclo, desde, hacia, a, b, veto) in [
            (aviso - 1, DESTINO, ORIGEN, 0.6, 0.4, false),
            (aviso, DESTINO, ORIGEN, 0.6, 0.4, true),
            (aviso, DESTINO, ORIGEN, 0.6, 0.6, true),
            (golpe - 1, DESTINO, ORIGEN, 0.6, 0.7, false),
            (aviso, DESTINO, CENTRO_REFUGIO, 0.6, 0.3, false),
            (aviso, ORIGEN, DESTINO, 0.6, 0.3, false),
            (golpe, DESTINO, ORIGEN, 0.6, 0.4, false),
        ] {
            p.cycles = ciclo;
            let proteccion = guardian::proteccion_durante_aviso(&p);
            assert_eq!(
                animal::evitar_salida_durante_aviso(proteccion.as_ref(), desde, hacia, a, b),
                veto
            );
        }
        p.cycles = aviso;
        p.guardian.refugios[0].tipo = guardian::AccionGuardian::Turbera;
        assert!(guardian::proteccion_durante_aviso(&p).is_none());
        p.guardian.refugios[0].tipo = guardian::AccionGuardian::Bosque;
        p.guardian.refugios[0].hasta = aviso;
        assert!(guardian::proteccion_durante_aviso(&p).is_none());
    }

    #[test]
    fn conserva_guardado_y_no_encadena_movimientos_ni_pisa_destinos() {
        let (mut p, params, id, _) = preparar();
        let size = params.animals[&id].size;
        let slot = size as usize;
        let energia = p.guardian.energia;
        assert!(abrir(&mut p, &params, ORIGEN, DESTINO, id));
        assert_eq!(p.guardian.energia, energia - COSTE as f32);
        assert!(!abrir(&mut p, &params, ORIGEN, DESTINO, id));
        let guardado = rmp_serde::to_vec(&p).unwrap();
        let mut p: Planet = rmp_serde::from_slice(&guardado).unwrap();
        let r = activo(&p, ORIGEN, id).unwrap();
        assert_eq!(r.destino, DESTINO);
        assert_eq!(r.hasta, p.cycles + DURACION);
        // Un tramo que arranca en el destino no puede recibir y despachar en el mismo tick.
        p.corredores.push(Corredor {
            origen: DESTINO,
            destino: Coords(69, 32),
            id,
            hasta: r.hasta,
        });
        p.map[Coords(69, 32)] = p.map[DESTINO].clone();
        p.map[DESTINO].biomass *= 0.8;
        let mut sim = Sim::new(&p, &params);
        let intervalo = params.sim.animal_sim_interval as u64;
        p.cycles = p.cycles.div_ceil(intervalo) * intervalo;
        p.map[DESTINO].animal[slot] = Some(Animal {
            id,
            n: 0.9,
            evo_exp: 0.0,
        });
        // Primero prueba solo la ruta original con la plaza ocupada.
        let segundo = p.corredores.pop().unwrap();
        assert!(mover(&mut p, &mut sim, &params).is_empty());
        assert_eq!(p.map[DESTINO].animal[slot].unwrap().n, 0.9);
        p.map[DESTINO].animal[slot] = None;
        p.corredores.push(segundo);
        assert_eq!(mover(&mut p, &mut sim, &params), [(DESTINO, size)]);
        assert!(p.map[ORIGEN].animal[slot].is_none());
        assert!(p.map[Coords(69, 32)].animal[slot].is_none());
        assert_eq!(p.map[DESTINO].animal[slot].unwrap().n, 0.5);
        p.cycles = r.hasta;
        guardian::advance(&mut p);
        assert!(p.corredores.is_empty());
    }
}
