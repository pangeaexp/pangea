//! Pangea: predicciones del guardián (fase 2 de las Tres Leyes de la Futúrica).
//!
//! Al abrirse un capítulo en La Tierra, el juego plantea una pregunta sobre el futuro. Antes de
//! una extinción pregunta si sobrevivirá más de la mitad de las poblaciones de animales. En el
//! resto de capítulos pregunta si una magnitud (temperatura, CO₂ u oxígeno) superará su valor de
//! hoy dentro del plazo de la Primera Ley. El jugador responde sí o no, y la simulación lo
//! resuelve en su fecha con un informe. Los aciertos dan los logros de «Perspicacia».
//!
//! El guardián no gana nada en la partida por acertar: así sigue sin poder cambiar el curso de
//! la vida.

use super::geologia::Perdida;
use super::tendencia::{self, Magnitud, Tendencia};
use super::*;
use serde::{Deserialize, Serialize};

/// Aciertos para los logros de Perspicacia.
pub const ACIERTOS_PERSPICACIA: u32 = 3;
pub const ACIERTOS_GRAN_PERSPICACIA: u32 = 10;
/// Predicciones sin resolver que se guardan como máximo.
const MAX_PENDIENTES: usize = 12;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Pregunta {
    /// ¿Pasará `magnitud` de `valor` en el ciclo `ciclo_hasta`?
    Tendencia {
        magnitud: Magnitud,
        valor: f64,
        ciclo_hasta: u64,
    },
    /// ¿Sobrevivirá a la extinción `id` más de la mitad de las poblaciones de animales?
    Extincion { id: String },
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Prediccion {
    pub pregunta: Pregunta,
    pub ciclo_desde: u64,
    /// La respuesta del jugador: true = sí.
    pub respuesta: Option<bool>,
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Predicciones {
    /// Pregunta del último capítulo, aún sin responder.
    pub abierta: Option<Prediccion>,
    /// Predicciones respondidas que esperan su fecha.
    pub pendientes: Vec<Prediccion>,
    pub aciertos: u32,
    pub fallos: u32,
}

impl Predicciones {
    pub fn total(&self) -> u32 {
        self.aciertos + self.fallos
    }

    /// Guarda la respuesta del jugador a la pregunta abierta.
    pub fn responder(&mut self, respuesta: bool) {
        if let Some(mut p) = self.abierta.take() {
            p.respuesta = Some(respuesta);
            self.pendientes.push(p);
            let sobran = self.pendientes.len().saturating_sub(MAX_PENDIENTES);
            self.pendientes.drain(..sobran);
        }
    }
}

/// Plantea la pregunta del capítulo que se acaba de abrir. `capitulo` es su contenido.
pub fn plantear(planet: &mut Planet, params: &Params, capitulo: &ReportContent) {
    if !guardian::activo(planet) {
        return;
    }
    let pregunta = match capitulo {
        ReportContent::EventExtincionCerca { id } => Some(Pregunta::Extincion { id: id.clone() }),
        // Tras la extinción ya no hay nada que preguntar sobre ella; el siguiente capítulo
        // traerá otra pregunta.
        ReportContent::EventExtincion { .. } => None,
        _ => pregunta_de_tendencia(planet, params),
    };
    planet.predicciones.abierta = pregunta.map(|pregunta| Prediccion {
        pregunta,
        ciclo_desde: planet.cycles,
        respuesta: None,
    });
}

/// Pregunta sobre una magnitud: la que muestre una señal lenta o, si no hay, por turnos
/// (temperatura, CO₂, oxígeno).
fn pregunta_de_tendencia(planet: &Planet, params: &Params) -> Option<Pregunta> {
    let p = &planet.predicciones;
    let turno = (p.total() as usize + p.pendientes.len()) % Magnitud::TODAS.len();
    // Segunda Ley: si una de las magnitudes cambia en silencio, la pregunta va sobre ella.
    let magnitud = super::senales::buscar(planet, params)
        .iter()
        .find_map(|s| match s.serie {
            super::senales::Serie::Magnitud(m) => Some(m),
            _ => None,
        })
        .unwrap_or(Magnitud::TODAS[turno]);
    let puntos = tendencia::puntos(planet, params, |r| magnitud.valor(r));
    let t = Tendencia::ajustar(&puntos, magnitud.escala())?;
    Some(Pregunta::Tendencia {
        magnitud,
        valor: redondear(magnitud, t.valor_actual),
        ciclo_hasta: tendencia::ciclo_hasta(planet.cycles, t.horizonte(), params),
    })
}

/// Valor de la pregunta, redondeado como se muestra: 0,1 °C, 1 ppm, 0,1 %.
fn redondear(m: Magnitud, v: f64) -> f64 {
    match m {
        Magnitud::Co2 => v.round(),
        _ => (v * 10.0).round() / 10.0,
    }
}

/// Resuelve las predicciones de tendencia que llegan a su fecha. Va después de registrar la
/// Historia del ciclo.
pub fn advance(planet: &mut Planet, params: &Params) {
    if planet.predicciones.pendientes.is_empty()
        || planet.cycles % params.history.interval_cycles != 0
    {
        return;
    }
    let Some(actual) = planet.stat.history().front() else {
        return;
    };
    let cycles = planet.cycles;
    let mut resueltas = Vec::new();
    planet.predicciones.pendientes.retain(|p| match &p.pregunta {
        Pregunta::Tendencia {
            magnitud,
            valor,
            ciclo_hasta,
        } if *ciclo_hasta <= cycles => {
            let real = magnitud.valor(actual);
            resueltas.push((p.clone(), real > *valor, real));
            false
        }
        _ => true,
    });
    for (p, resultado, real) in resueltas {
        anotar(planet, cycles, p, resultado, real);
    }
}

/// Resuelve las predicciones sobre una extinción que acaba de llegar. `perdida` son las
/// poblaciones de animales perdidas (None si no había animales: entonces la pregunta no
/// cuenta).
pub fn resolver_extincion(planet: &mut Planet, id: &str, perdida: Option<Perdida>) {
    if planet
        .predicciones
        .abierta
        .as_ref()
        .is_some_and(|p| matches!(&p.pregunta, Pregunta::Extincion { id: e } if e == id))
    {
        planet.predicciones.abierta = None;
    }
    let mut resueltas = Vec::new();
    planet.predicciones.pendientes.retain(|p| match &p.pregunta {
        Pregunta::Extincion { id: e } if e == id => {
            resueltas.push(p.clone());
            false
        }
        _ => true,
    });
    let Some(perdida) = perdida else {
        return;
    };
    let cycles = planet.cycles;
    for p in resueltas {
        anotar(
            planet,
            cycles,
            p,
            perdida.mayoria_sobrevive(),
            perdida.fraccion(),
        );
    }
}

fn anotar(planet: &mut Planet, cycles: u64, p: Prediccion, resultado: bool, real: f64) {
    let Some(respuesta) = p.respuesta else {
        return;
    };
    let acierto = respuesta == resultado;
    let pr = &mut planet.predicciones;
    if acierto {
        pr.aciertos += 1;
    } else {
        pr.fallos += 1;
    }
    let content = ReportContent::EventPrediccion {
        pregunta: p.pregunta,
        respuesta,
        acierto,
        real: real as f32,
        aciertos: pr.aciertos,
        total: pr.total(),
    };
    planet.reports.append(cycles, content);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tendencia(ciclo_hasta: u64) -> Prediccion {
        Prediccion {
            pregunta: Pregunta::Tendencia {
                magnitud: Magnitud::Temperatura,
                valor: 20.0,
                ciclo_hasta,
            },
            ciclo_desde: 0,
            respuesta: None,
        }
    }

    #[test]
    fn responder_mueve_la_pregunta_a_pendientes() {
        let mut p = Predicciones {
            abierta: Some(tendencia(100)),
            ..Default::default()
        };
        p.responder(true);
        assert!(p.abierta.is_none());
        assert_eq!(p.pendientes[0].respuesta, Some(true));
        // Sin pregunta abierta no pasa nada
        p.responder(false);
        assert_eq!(p.pendientes.len(), 1);
    }

    #[test]
    fn extincion_cuenta_aciertos_y_fallos() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let pregunta = |r| Prediccion {
            pregunta: Pregunta::Extincion {
                id: "permico".into(),
            },
            ciclo_desde: 0,
            respuesta: Some(r),
        };
        planet.predicciones.pendientes = vec![pregunta(true), pregunta(false), tendencia(10)];
        let perdida = |perdidos, antes| Some(Perdida { perdidos, antes });
        resolver_extincion(&mut planet, "permico", perdida(80, 100));
        assert_eq!(planet.predicciones.aciertos, 1);
        assert_eq!(planet.predicciones.fallos, 1);
        assert_eq!(planet.predicciones.pendientes.len(), 1);
        // 499 de 1.000 perdidas se redondea a 50 %, pero sobrevive la mayoría
        planet.predicciones.pendientes.push(pregunta(true));
        resolver_extincion(&mut planet, "permico", perdida(499, 1000));
        assert_eq!(planet.predicciones.aciertos, 2);
        planet.predicciones.pendientes.push(pregunta(true));
        resolver_extincion(&mut planet, "permico", perdida(500, 1000));
        assert_eq!(planet.predicciones.fallos, 2);
        // Sin animales no cuenta
        planet.predicciones.pendientes.push(pregunta(true));
        resolver_extincion(&mut planet, "permico", None);
        assert_eq!(planet.predicciones.total(), 4);
        assert_eq!(planet.predicciones.pendientes.len(), 1);
    }

    #[test]
    fn preguntas_por_capitulo() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        while planet.cycles < 400 {
            planet.advance(&mut sim, &params);
        }
        plantear(
            &mut planet,
            &params,
            &ReportContent::EventExtincionCerca {
                id: "ordovicico".into(),
            },
        );
        assert!(matches!(
            planet.predicciones.abierta.as_ref().unwrap().pregunta,
            Pregunta::Extincion { .. }
        ));
        plantear(
            &mut planet,
            &params,
            &ReportContent::EventPeriodoNuevo {
                periodo: "ordovicico".into(),
            },
        );
        let Pregunta::Tendencia { ciclo_hasta, .. } =
            planet.predicciones.abierta.as_ref().unwrap().pregunta
        else {
            panic!("debía ser de tendencia");
        };
        assert!(ciclo_hasta > planet.cycles);
        // Se responde y se resuelve al llegar la fecha, con un informe
        planet.predicciones.responder(true);
        while planet.cycles <= ciclo_hasta {
            planet.advance(&mut sim, &params);
        }
        assert_eq!(planet.predicciones.total(), 1);
        assert!(
            planet
                .reports
                .iter()
                .any(|r| matches!(r.content, ReportContent::EventPrediccion { .. }))
        );
    }
}
