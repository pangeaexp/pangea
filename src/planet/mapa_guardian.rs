//! Demostración aislada, no equivale a las acciones de la campaña.
use super::{
    riesgo_antropoceno::{Factor, Riesgo, diagnosticar},
    *,
};
use geom::Coords;

pub(crate) const ZORROS_DEMO: [Coords; 2] = [Coords(67, 32), Coords(69, 32)];
pub(crate) const NOMBRE: &str = "Mapa de riesgo de prueba";

pub(crate) fn es_mapa(p: &Planet) -> bool {
    p.basics.name == NOMBRE && p.cycles == geologia::CICLO_PRESENTE
}

pub(crate) fn cargar() -> Planet {
    let raw = include_bytes!("../../lab/guardian-riesgo.msgpack");
    let mut p: Planet = rmp_serde::from_slice(raw).expect("mapa sintético del Guardián");
    geologia::migrar_reloj(&mut p);
    p
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Intervencion {
    Reforzar,
    Corredor(Coords),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Efecto {
    Reforzado,
    Desplazado(Coords),
    NoAplicado,
}

/// Una sola ronda experimental. No cambia el reloj, las reglas ni la serialización.
#[derive(Default)]
pub(crate) struct PlanDemo {
    acciones: [Option<Intervencion>; 2],
    efectos: [Option<Efecto>; 2],
    evaluado: bool,
}

impl PlanDemo {
    pub fn posicion(&self, i: usize) -> Coords {
        match self.efectos[i] {
            Some(Efecto::Desplazado(q)) => q,
            _ => ZORROS_DEMO[i],
        }
    }

    pub fn restantes(&self) -> usize {
        self.acciones.iter().filter(|a| a.is_none()).count()
    }

    pub fn accion(&self, i: usize) -> Option<Intervencion> {
        self.acciones[i]
    }
    pub fn efecto(&self, i: usize) -> Option<Efecto> {
        self.efectos[i]
    }
    pub fn evaluable(&self) -> bool {
        !self.evaluado && self.restantes() < self.acciones.len()
    }

    fn riesgo(planet: &Planet, params: &Params, i: usize) -> Option<Riesgo> {
        diagnosticar(
            planet,
            ZORROS_DEMO[i],
            AnimalId::from("fox").unwrap(),
            params,
        )
    }

    pub fn opciones(&self, planet: &Planet, params: &Params, i: usize) -> (bool, Option<Coords>) {
        if self.evaluado || self.acciones[i].is_some() {
            return (false, None);
        }
        let Some(r) = Self::riesgo(planet, params, i) else {
            return (false, None);
        };
        let destino = r
            .destino
            .map(|(q, _)| q)
            .filter(|q| !self.acciones.contains(&Some(Intervencion::Corredor(*q))));
        (r.limites.contains(&Factor::Biomasa), destino)
    }

    pub fn elegir(&mut self, planet: &Planet, params: &Params, i: usize, accion: Intervencion) {
        let (refuerzo, destino) = self.opciones(planet, params, i);
        match accion {
            Intervencion::Reforzar if refuerzo => self.acciones[i] = Some(accion),
            Intervencion::Corredor(q) if destino == Some(q) => self.acciones[i] = Some(accion),
            _ => (),
        }
    }

    pub fn evaluar(&mut self, planet: &mut Planet, params: &Params) {
        if !es_mapa(planet) || !self.evaluable() {
            return;
        }
        self.evaluado = true;
        let id = AnimalId::from("fox").unwrap();
        let slot = params.animals[&id].size as usize;
        for (i, p) in ZORROS_DEMO.into_iter().enumerate() {
            let Some(accion) = self.acciones[i] else {
                continue;
            };
            let Some(r) = Self::riesgo(planet, params, i) else {
                self.efectos[i] = Some(Efecto::NoAplicado);
                continue;
            };
            self.efectos[i] = Some(match accion {
                Intervencion::Reforzar if r.limites.contains(&Factor::Biomasa) => {
                    planet.map[p].biomass = params.sim.animal_cap_max_biomass;
                    Efecto::Reforzado
                }
                Intervencion::Corredor(q) if r.destino.is_some_and(|(d, _)| d == q) => {
                    let animal = planet.map[p].animal[slot].take();
                    planet.map[q].animal[slot] = animal;
                    Efecto::Desplazado(q)
                }
                _ => Efecto::NoAplicado,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intervenciones_del_mapa_publicado_son_aisladas() {
        let mut p = cargar();
        let params = crate::assets::params_de_prueba();
        assert!(es_mapa(&p));
        let id = AnimalId::from("fox").unwrap();
        let slot = params.animals[&id].size as usize;
        let [calor, bosque] = ZORROS_DEMO;
        let mut plan = PlanDemo::default();
        assert_eq!(
            diagnosticar(&p, calor, id, &params).unwrap().limites,
            [Factor::Calor]
        );
        assert_eq!(
            diagnosticar(&p, bosque, id, &params).unwrap().limites,
            [Factor::Biomasa]
        );
        let destino = plan.opciones(&p, &params, 0).1.unwrap();
        assert_eq!(destino, Coords(68, 32));
        plan.elegir(&p, &params, 0, Intervencion::Corredor(destino));
        plan.elegir(&p, &params, 1, Intervencion::Reforzar);
        let temperatura = p.map[bosque].temp;
        p.basics.name = "Campaña".into();
        plan.evaluar(&mut p, &params);
        assert!(p.map[calor].animal[slot].is_some());
        p.basics.name = NOMBRE.into();
        plan.evaluar(&mut p, &params);
        assert_eq!(plan.efecto(0), Some(Efecto::Desplazado(destino)));
        assert_eq!(plan.efecto(1), Some(Efecto::Reforzado));
        assert!(p.map[calor].animal[slot].is_none());
        assert_eq!(p.map[destino].animal[slot].unwrap().id, id);
        assert_eq!(p.map[bosque].temp, temperatura);
        assert_eq!(p.cycles, geologia::CICLO_PRESENTE);
        assert!(!plan.evaluable());
    }
}
