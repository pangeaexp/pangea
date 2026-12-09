//! Ensayo aislado: dos futuros, el mismo planeta y el mismo estado del motor.
use super::{animal, corredores, geologia, guardian, sim::CoordsConverter, *};
use geom::{Coords, Direction};
use rand::{SeedableRng, rngs::SmallRng};

pub(crate) const NOMBRE: &str = "Tierra de prueba · Futúrica";
pub(crate) const ZORRO_OESTE: Coords = Coords(28, 48);
const DESPUES: u64 = 5;

fn golpe() -> u64 {
    geologia::ciclo_de(geologia::extincion("sexta").expect("sexta extinción").ma)
}

pub(crate) fn durante_aviso(p: &Planet) -> bool {
    guardian::activo(p) && (golpe() - geologia::CICLOS_AVISO_EXTINCION..golpe()).contains(&p.cycles)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Observacion {
    pub primera_llegada: Option<u64>,
    pub a_cubierto: bool,
    pub presente_despues: bool,
}

struct Rama {
    planeta: Planet,
    sim: Sim,
    obs: Observacion,
}

pub(crate) struct Ensayo {
    pub origen: Coords,
    pub destino: Coords,
    pub id: AnimalId,
    pub ciclo_inicial: u64,
    pub procesados: u64,
    slot: usize,
    ramas: [Rama; 2],
}

pub(crate) fn destino(p: &Planet, params: &Params, origen: Coords, id: AnimalId) -> Option<Coords> {
    if !durante_aviso(p) || !p.map.in_range(origen) {
        return None;
    }
    let conv = CoordsConverter::new(p);
    let proteccion = guardian::golpe_por_casilla(p);
    if proteccion[origen] < 1.0 {
        return None;
    }
    let attr = params.animals.get(&id)?;
    Direction::EIGHT_DIRS
        .into_iter()
        .filter_map(|d| conv.conv(origen + d.as_coords()))
        .filter(|&q| proteccion[q] < 1.0 && corredores::puede_abrir(p, params, origen, q, id))
        .max_by(|&a, &b| {
            animal::calc_cap(p, a, attr, params).total_cmp(&animal::calc_cap(p, b, attr, params))
        })
}

impl Ensayo {
    pub fn nuevo(
        p: &Planet,
        sim: &Sim,
        params: &Params,
        origen: Coords,
        id: AnimalId,
        destino: Coords,
    ) -> Option<Self> {
        if self::destino(p, params, origen, id)? != destino {
            return None;
        }
        let rama = || Rama {
            planeta: p.clone(),
            sim: sim.clone(),
            obs: Observacion::default(),
        };
        let mut ramas = [rama(), rama()];
        let semilla = rand::RngCore::next_u64(&mut sim.rng.clone());
        for rama in &mut ramas {
            rama.sim.semilla_futurica = Some(semilla);
        }
        if !corredores::abrir(&mut ramas[1].planeta, params, origen, destino, id) {
            return None;
        }
        Some(Self {
            origen,
            destino,
            id,
            ciclo_inicial: p.cycles,
            procesados: 0,
            slot: params.animals[&id].size as usize,
            ramas,
        })
    }

    pub fn total(&self) -> u64 {
        2 * (golpe() + DESPUES - self.ciclo_inicial)
    }

    pub fn resultados(&self) -> Option<[Observacion; 2]> {
        (self.procesados == self.total()).then(|| [self.ramas[0].obs, self.ramas[1].obs])
    }

    /// Como máximo un ciclo por llamada; no bloquea la interfaz con toda la simulación.
    pub fn paso(&mut self, params: &Params) {
        let total = self.total();
        if self.procesados == total {
            return;
        }
        let r = &mut self.ramas[usize::from(self.procesados >= total / 2)];
        let presente =
            |p: &Planet| p.map[self.destino].animal[self.slot].is_some_and(|a| a.id == self.id);
        // El golpe se calcula antes del movimiento en Planet::advance. En ese primer tramo
        // nadie mueve fauna ni refugios, de modo que esta es la exposición que usa geologia.
        if r.planeta.cycles + 1 == golpe() {
            r.obs.a_cubierto =
                presente(&r.planeta) && guardian::golpe_por_casilla(&r.planeta)[self.destino] < 1.0;
        }
        r.planeta.advance(&mut r.sim, params);
        if r.planeta.cycles < golpe() && presente(&r.planeta) {
            r.obs.primera_llegada.get_or_insert(r.planeta.cycles);
        }
        if r.planeta.cycles == golpe() + DESPUES {
            r.obs.presente_despues = presente(&r.planeta);
        }
        self.procesados += 1;
    }
}

/// Partida ficticia preparada, con dos poblaciones distintas en el mismo mapa de campaña.
pub(crate) fn escenario(params: &Params) -> (Planet, Sim) {
    let mut p: Planet = rmp_serde::from_slice(include_bytes!("../../lab/futurica-tierra.msgpack"))
        .expect("mapa de laboratorio");
    p.basics.name = NOMBRE.into();
    p.guardian.energia = guardian::ENERGIA_MAX;
    let id = AnimalId::from("fox").unwrap();
    let slot = params.animals[&id].size as usize;
    let mut sim = Sim::new(&p, params);
    sim.rng = SmallRng::seed_from_u64(42);
    sim.semilla_futurica = Some(42);
    for centro in [Coords(31, 47), Coords(106, 47)] {
        assert!(p.guardian_actuar(guardian::AccionGuardian::Bosque, centro, &mut sim, params));
    }
    p.advance(&mut sim, params);
    // El aviso coincide con una actualización de fauna. Sitúa ambas poblaciones
    // ficticias después, para que la primera decisión ocurra antes de que migren.
    for q in [ZORRO_OESTE, Coords(103, 48)] {
        p.map[q].animal[slot] = Some(Animal {
            id,
            n: 0.5,
            evo_exp: 0.0,
        });
    }
    (p, sim)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dos_futuros_clonan_el_motor_y_dejan_intacto_el_original() {
        let params = crate::assets::params_de_prueba();
        let (p, sim) = escenario(&params);
        assert!(durante_aviso(&p));
        assert!(sim.capitulos.iter().any(
            |r| matches!(r, ReportContent::EventExtincionCerca { id } if id.as_str()=="sexta")
        ));
        let orig = rmp_serde::to_vec(&p).unwrap();
        let id = AnimalId::from("fox").unwrap();
        let mut rng = sim.rng.clone();
        let siguiente = rand::RngCore::next_u64(&mut rng);
        for q in [ZORRO_OESTE, Coords(103, 48)] {
            let destino = destino(&p, &params, q, id).expect("destino válido tras el aviso");
            let mut ensayo = Ensayo::nuevo(&p, &sim, &params, q, id, destino).unwrap();
            assert!(ensayo.resultados().is_none());
            assert_eq!(
                ensayo.ramas[0].planeta.guardian.energia - ensayo.ramas[1].planeta.guardian.energia,
                15.0
            );
            assert!(ensayo.ramas[0].planeta.corredores.is_empty());
            assert_eq!(ensayo.ramas[1].planeta.corredores.len(), 1);
            let mut repetido = Ensayo::nuevo(&p, &sim, &params, q, id, destino).unwrap();
            while ensayo.resultados().is_none() {
                let antes = ensayo.procesados;
                ensayo.paso(&params);
                repetido.paso(&params);
                assert_eq!(ensayo.procesados, antes + 1);
            }
            assert!(
                ensayo
                    .ramas
                    .iter()
                    .all(|r| r.planeta.cycles == golpe() + DESPUES)
            );
            assert_eq!(ensayo.resultados(), repetido.resultados());
            let resultado = ensayo.resultados().unwrap();
            assert!(
                resultado
                    .iter()
                    .all(|r| !r.a_cubierto || r.primera_llegada.is_some())
            );
            assert_eq!(rmp_serde::to_vec(&p).unwrap(), orig);
            assert_eq!(rand::RngCore::next_u64(&mut sim.rng.clone()), siguiente);
            eprintln!(
                "FUTÚRICA origen={q:?} destino={destino:?} pasos={} resultado={resultado:?}",
                ensayo.total()
            );
        }
    }
}
