use arrayvec::ArrayVec;
use geom::Direction;
use misc::{calc_congestion_rate, range_to_livability_trapezoid};
use rand::{Rng, seq::IndexedRandom};

use super::*;

impl Tile {
    pub fn largest_animal(&self) -> Option<&Animal> {
        match self.animal {
            [_, _, Some(ref animal)] => Some(animal),
            [_, Some(ref animal), None] => Some(animal),
            [Some(ref animal), None, None] => Some(animal),
            _ => None,
        }
    }
}

struct MovimientoAnimal {
    hay_corredores: bool,
    proteccion: Option<Array2d<f32>>,
    llegadas: Vec<(Coords, AnimalSize)>,
}

pub fn sim_animal(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    if planet.cycles % params.sim.animal_sim_interval as u64 != 0 {
        return;
    }

    let mut movimiento = MovimientoAnimal {
        hay_corredores: !planet.corredores.is_empty()
            && super::riesgo_antropoceno::disponible(planet),
        proteccion: super::guardian::proteccion_durante_aviso(planet),
        llegadas: Vec::new(),
    };
    for p in planet.map.iter_idx() {
        for size in AnimalSize::iter() {
            // La población trasladada ya tuvo su demografía en el origen.
            if !movimiento.llegadas.contains(&(p, size)) {
                process_each_animal(planet, sim, p, size, params, &mut movimiento);
            }
        }
    }

    // Count
    for n in planet.stat.animals.values_mut() {
        *n = 0.0;
    }

    for p in planet.map.iter_idx() {
        for size in AnimalSize::iter() {
            if let Some(animal) = &planet.map[p].animal[size as usize] {
                *planet.stat.animals.entry(animal.id).or_default() += animal.n;
            }
        }
    }
}

fn process_each_animal(
    planet: &mut Planet,
    sim: &mut Sim,
    p: Coords,
    size: AnimalSize,
    params: &Params,
    movimiento: &mut MovimientoAnimal,
) {
    let (animal_id, attr, n) = if let Some(ref mut animal) = planet.map[p].animal[size as usize] {
        (animal.id, &params.animals[&animal.id], animal.n)
    } else {
        return;
    };
    let planet_size = planet.map.size();

    // Animal growth
    let growth_speed = params.sim.animal_growth_speed;
    let cap = calc_cap(planet, p, attr, params);
    let ratio = n / cap;
    let dn = growth_speed * ratio * (-ratio + 1.0);
    let dn = dn.clamp(
        -params.sim.animal_growth_speed_max,
        params.sim.animal_growth_speed_max,
    );
    let new_n = (n + dn).min(1.0);

    if new_n < params.sim.animal_extinction_threshold {
        planet.map[p].animal[size as usize] = None;
        return;
    }

    planet.map[p].animal[size as usize].as_mut().unwrap().n = new_n;

    // Fission
    let cr = calc_congestion_rate(p, planet_size, |p| {
        if let Some(other_animal) = &planet.map[p].animal[size as usize] {
            if animal_id == other_animal.id {
                1.0
            } else {
                let other_attr = &params.animals[&other_animal.id];
                if attr
                    .habitat
                    .compete_at_biome(&other_attr.habitat, planet.map[p].biome)
                {
                    params.sim.animal_congestion_weight_by_other_animals
                } else {
                    0.0
                }
            }
        } else {
            0.0
        }
    });
    let prob = (params.sim.coef_animal_fisson_a * (params.sim.coef_animal_fisson_b * new_n - cr))
        .clamp(0.0, 1.0);
    if sim.rng.random_bool(prob.into()) {
        let mut target_tiles: ArrayVec<Coords, 8> = ArrayVec::new();
        for d in Direction::EIGHT_DIRS {
            if let Some(p_next) = sim.convert_p_cyclic(p + d.as_coords())
                && can_fisson_to(planet, p_next, attr, params, sim)
                && calc_cap(planet, p_next, attr, params) > params.sim.animal_extinction_threshold
            {
                target_tiles.push(p_next);
            }
        }
        if let Some(p_target) = target_tiles.choose(&mut sim.rng) {
            let animal = planet.map[p].animal[size as usize].as_mut().unwrap();
            animal.n /= 2.0;
            planet.map[*p_target].animal[size as usize] = Some(*animal);
            movimiento.llegadas.retain(|&l| l != (*p_target, size));
        }
    }

    // Evolution
    // Pangea: en La Tierra cada especie evoluciona en sus descendientes reales, en su época.
    let tierra = super::guardian::activo(planet);
    let animal = planet.map[p].animal[size as usize].as_mut().unwrap();
    animal.evo_exp += animal.n;
    if animal.evo_exp >= params.sim.needed_evo_exp_to_evolve {
        animal.evo_exp = 0.0;
        let evolve_prob =
            params.sim.base_evolution_prob * (planet.state.animal_evolution as f32 / 100.0);
        if sim.rng.random_bool(evolve_prob.into())
            && let Some(evolve_to) = if tierra {
                super::especies::evoluciona_a(
                    &animal.id,
                    super::geologia::ma(planet.cycles),
                    &mut sim.rng,
                )
            } else {
                sim.animal_evolution_table.evolve_to(&animal.id, &mut sim.rng)
            }
        {
            for &d in [Coords(0, 0)]
                .iter()
                .chain(geom::CHEBYSHEV_DISTANCE_1_COORDS)
                .chain(geom::CHEBYSHEV_DISTANCE_2_COORDS)
            {
                let Some(p_adj) = sim.convert_p_cyclic(p + d) else {
                    continue;
                };
                let target_attr = &params.animals[&evolve_to];
                let cap = calc_cap(planet, p_adj, target_attr, params);
                if cap > 0.0 {
                    planet.map[p_adj].animal[target_attr.size as usize] = Some(Animal {
                        id: evolve_to,
                        n: 1.0,
                        evo_exp: 0.0,
                    });
                    movimiento.llegadas.retain(|&l| l != (p_adj, target_attr.size));
                    if !planet.stat.animals.contains_key(&evolve_to) {
                        planet.reports.append(
                            planet.cycles,
                            ReportContent::EventAnimalBorn {
                                animal: evolve_to,
                                pos: p,
                            },
                        );
                    }
                    break;
                }
            }

            return;
        } else if sim.rng.random_bool(calc_civ_prob(planet, attr, params).into()) {
            // Civilize
            if sim.domain[p].is_none() {
                super::civ::civilize_animal(planet, params, p, animal_id, false);
            }
        }
    }

    // Random kill by congestion
    let prob = (params.sim.coef_animal_kill_by_congestion_a
        * (cr - params.sim.coef_animal_kill_by_congestion_b))
        .clamp(0.0, 1.0);
    if sim.rng.random_bool(prob.into()) {
        planet.map[p].animal[size as usize] = None;
        return;
    }

    // Una sola oportunidad de moverse. Un corredor válido elige el destino;
    // no añade un sorteo antes del paseo ni un paseo si se rechaza el destino.
    if !sim.rng.random_bool(params.sim.animal_move_weight) {
        return;
    }
    let preferido = if movimiento.hay_corredores {
        super::corredores::destino_preferido(planet, params, p, animal_id)
    } else {
        None
    };
    let destino = preferido.or_else(|| {
        let dir = Direction::EIGHT_DIRS.choose(&mut sim.rng).unwrap();
        sim.convert_p_cyclic(p + dir.as_coords())
    });
    if let Some(p_dest) = destino
        && planet.map[p_dest].animal[size as usize].is_none()
    {
        let cap_dest = calc_cap(planet, p_dest, attr, params);
        let move_probability = (cap_dest / (cap + 0.001)).clamp(0.0, 1.0);
        if sim.rng.random_bool(move_probability.into())
            && !evitar_salida_durante_aviso(
                movimiento.proteccion.as_ref(),
                p,
                p_dest,
                cap,
                cap_dest,
            )
        {
            planet.map[p_dest].animal[size as usize] = planet.map[p].animal[size as usize].take();
            if preferido.is_some()
                || movimiento.hay_corredores
                    && super::corredores::activo(planet, p_dest, animal_id).is_some()
            {
                movimiento.llegadas.push((p_dest, size));
            }
        }
    }
}

/// Una población que ya está protegida no cambia un refugio por una casilla
/// igual o peor mientras dura el aviso. Una salida a mejor hábitat sigue abierta.
pub(super) fn evitar_salida_durante_aviso(
    proteccion: Option<&Array2d<f32>>,
    origen: Coords,
    destino: Coords,
    cap: f32,
    cap_destino: f32,
) -> bool {
    cap_destino <= cap && proteccion.is_some_and(|p| p[origen] < 1.0 && p[destino] == 1.0)
}

pub(super) fn factores_atmo_temp(
    planet: &Planet,
    p: Coords,
    attr: &AnimalAttr,
    params: &Params,
    temp_bonus: f32,
) -> (f32, f32) {
    let tile = &planet.map[p];

    let cap_temp = range_to_livability_trapezoid(
        (attr.temp.0 - temp_bonus, attr.temp.1 + temp_bonus),
        5.0,
        tile.temp,
    );
    let cap_oxygen = range_to_livability_trapezoid(
        params.sim.livable_oxygen_range[attr.size as usize],
        5.0,
        planet.atmo.partial_pressure(GasKind::Oxygen),
    );

    (cap_temp, cap_oxygen)
}

pub fn calc_cap_by_atmo_temp(
    planet: &Planet,
    p: Coords,
    attr: &AnimalAttr,
    params: &Params,
    temp_bonus: f32,
) -> f32 {
    let (temp, oxigeno) = factores_atmo_temp(planet, p, attr, params, temp_bonus);
    temp * oxigeno
}

pub(super) fn factores_habitat(
    planet: &Planet,
    p: Coords,
    attr: &AnimalAttr,
    params: &Params,
) -> (f32, f32) {
    let tile = &planet.map[p];
    let cap_biomass_or_fertility = if tile.biome.is_land() {
        (tile.biomass / params.sim.animal_cap_max_biomass).clamp(0.0, 1.0)
    } else {
        tile.fertility.min(params.sim.animal_cap_max_fertility)
            / params.sim.animal_cap_max_fertility
    };

    let settlement_effect = if matches!(planet.map[p].structure, Some(Structure::Settlement(_))) {
        attr.settlement_effect
    } else {
        1.0
    };

    (cap_biomass_or_fertility, settlement_effect)
}

pub(super) fn calc_cap(planet: &Planet, p: Coords, attr: &AnimalAttr, params: &Params) -> f32 {
    if !attr.habitat.match_biome(planet.map[p].biome) {
        return 0.0;
    }
    let (recursos, asentamiento) = factores_habitat(planet, p, attr, params);
    recursos * calc_cap_by_atmo_temp(planet, p, attr, params, 0.0) * asentamiento
}

fn calc_civ_prob(planet: &Planet, attr: &AnimalAttr, params: &Params) -> f32 {
    if !crate::tutorial::CIVILIZEABLE.load(std::sync::atomic::Ordering::Relaxed) {
        return 0.0;
    }
    // Pangea: en La Tierra solo los humanos forman civilizaciones, y lo hacen al aparecer
    // (especies::civilizacion_humana), no por azar.
    if super::guardian::activo(planet) {
        return 0.0;
    }

    let mut existing_civ_factor = 1.0;
    for civ in planet.civs.values() {
        existing_civ_factor *=
            params.sim.civ_prob_factor_by_existing_civs[civ.current_age() as usize]
    }

    let biome_factor = if attr.habitat.match_biome(Biome::Ocean) {
        params.sim.civ_prob_aquatic
    } else {
        1.0
    };

    params.sim.base_civ_prob
        * (planet.state.civ_prob as f32 / 100.0)
        * attr.civ_prob
        * biome_factor
        * params.sim.civ_prob_factor_by_size[attr.size as usize]
        * existing_civ_factor
}

fn can_fisson_to(
    planet: &Planet,
    p: Coords,
    attr: &AnimalAttr,
    params: &Params,
    sim: &mut Sim,
) -> bool {
    let Some(other_animal) = &planet.map[p].animal[attr.size as usize] else {
        return true;
    };

    if attr.evolve_from.iter().any(|(id, _)| *id == other_animal.id) {
        sim.rng.random_bool(params.sim.animal_fission_overwrite_prob)
    } else {
        false
    }
}

impl AnimalHabitat {
    pub fn match_biome(&self, biome: Biome) -> bool {
        match self {
            Self::Land => biome.is_land(),
            Self::Sea => biome.is_sea(),
            Self::Biomes(biomes) => biomes.contains(&biome),
        }
    }

    pub fn compete_at_biome(&self, other: &Self, biome: Biome) -> bool {
        self.match_biome(biome) && other.match_biome(biome)
    }
}
