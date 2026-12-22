//! Pangea: predicciones del guardián (fase 2 de las Tres Leyes de la Futúrica).
//!
//! Al abrirse un capítulo en La Tierra, el juego plantea una pregunta sobre el futuro. Antes de
//! una extinción pregunta si desaparecerá más de cierta parte de las poblaciones de animales, un
//! poco por encima o por debajo de la pérdida esperada. En el resto de capítulos pregunta si una
//! magnitud (temperatura, CO₂ u oxígeno) seguirá su tendencia al menos hasta la mitad de lo que
//! prevé la Primera Ley, o si se quedará antes: las tendencias suelen romperse, y con una sola
//! forma de preguntar la respuesta sería siempre la misma. El jugador responde sí o no, y la simulación lo resuelve en su fecha con
//! un informe. Los aciertos dan los logros de «Perspicacia».
//!
//! El guardián no gana nada en la partida por acertar: así sigue sin poder cambiar el curso de
//! la vida.

use super::geologia::Perdida;
use super::tendencia::{self, Magnitud, Tendencia};
use super::*;
use serde::{Deserialize, Serialize};
use strum::AsRefStr;

/// Aciertos para los logros de Perspicacia.
pub const ACIERTOS_PERSPICACIA: u32 = 3;
pub const ACIERTOS_GRAN_PERSPICACIA: u32 = 10;
/// Predicciones sin resolver que se guardan como máximo.
const MAX_PENDIENTES: usize = 12;
/// Puntos porcentuales entre la pérdida esperada de una extinción y la de la pregunta. Si casi no
/// quedan supervivientes, la mitad de los que quedan (en el Pérmico, 2 puntos).
const MARGEN_EXTINCION: f64 = 8.0;
/// Cambio máximo que se da por previsto en una pregunta: el CO₂ y el oxígeno, hasta el doble o la
/// mitad; la temperatura, en °C. Cuando el reloj cambia de tramo la Primera Ley puede dispararse.
const MAX_FACTOR: f64 = 2.0;
const MAX_GRADOS: f64 = 6.0;

/// Qué se pregunta sobre el valor de una magnitud.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, AsRefStr)]
#[strum(serialize_all = "kebab-case")]
pub enum Sentido {
    /// ¿Habrá subido hasta el valor o más?
    Sube,
    /// ¿Habrá bajado hasta el valor o menos?
    Baja,
    /// ¿Seguirá por encima del valor? (viene bajando)
    Encima,
    /// ¿Seguirá por debajo del valor? (viene subiendo)
    Debajo,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Pregunta {
    /// ¿Cómo estará `magnitud` respecto a `valor` en el ciclo `ciclo_hasta`?
    Tendencia {
        magnitud: Magnitud,
        valor: f64,
        ciclo_hasta: u64,
        /// Qué se pregunta. None en las partidas anteriores, donde se preguntaba si
        /// pasaría de `valor`.
        #[serde(default)]
        sentido: Option<Sentido>,
    },
    /// ¿Desaparecerá en la extinción `id` más del `umbral` % de las poblaciones de animales?
    Extincion {
        id: String,
        /// None en las partidas anteriores, donde se preguntaba si sobreviviría más de la mitad.
        #[serde(default)]
        umbral: Option<u32>,
    },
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
pub fn plantear(planet: &mut Planet, sim: &Sim, params: &Params, capitulo: &ReportContent) {
    if !guardian::activo(planet) {
        return;
    }
    let pregunta = match capitulo {
        ReportContent::EventExtincionCerca { id } => Some(Pregunta::Extincion {
            id: id.clone(),
            umbral: geologia::extincion(id)
                .map(|e| umbral_extincion(planet, geologia::perdida_esperada(planet, sim, e))),
        }),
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

/// Cara o cruz para variar las preguntas. Depende de cuántos animales hay, para que cambie de una
/// partida a otra y no al recargar.
fn cara(planet: &Planet) -> bool {
    let animales: f64 = planet.stat.animals.values().map(|n| *n as f64).sum();
    animales as u64 % 2 == 0
}

/// Porcentaje de la pregunta sobre una extinción: algo menos o algo más que la pérdida esperada
/// (0 a 1).
fn umbral_extincion(planet: &Planet, esperada: f32) -> u32 {
    let esperada = esperada as f64 * 100.0;
    let margen = MARGEN_EXTINCION.min((100.0 - esperada) / 2.0);
    let umbral = if cara(planet) {
        esperada - margen
    } else {
        esperada + margen
    };
    umbral.round() as u32
}

/// Pregunta sobre una magnitud: la que muestre una señal lenta o, si no hay, por turnos
/// (temperatura, CO₂, oxígeno). No repite una pregunta que ya está respondida y espera la misma
/// fecha, como en los capítulos seguidos del programa de Marte.
fn pregunta_de_tendencia(planet: &Planet, params: &Params) -> Option<Pregunta> {
    let p = &planet.predicciones;
    let turno = (p.total() as usize + p.pendientes.len()) % Magnitud::TODAS.len();
    // Segunda Ley: si una de las magnitudes cambia en silencio, la pregunta va sobre ella.
    let senal = super::senales::buscar(planet, params)
        .iter()
        .find_map(|s| match s.serie {
            super::senales::Serie::Magnitud(m) => Some(m),
            _ => None,
        });
    let turnos =
        (0..Magnitud::TODAS.len()).map(|i| Magnitud::TODAS[(turno + i) % Magnitud::TODAS.len()]);
    senal
        .into_iter()
        .chain(turnos)
        .find_map(|m| preguntar(planet, params, m))
}

fn preguntar(planet: &Planet, params: &Params, magnitud: Magnitud) -> Option<Pregunta> {
    let puntos = tendencia::puntos(planet, params, |r| magnitud.valor(r));
    let t = Tendencia::ajustar(&puntos, magnitud.escala())?;
    let ciclo_hasta = tendencia::ciclo_hasta(planet.cycles, t.horizonte(), params);
    let repetida = planet.predicciones.pendientes.iter().any(|p| {
        matches!(&p.pregunta, Pregunta::Tendencia { magnitud: m, ciclo_hasta: c, .. }
            if *m == magnitud && *c == ciclo_hasta)
    });
    if repetida {
        return None;
    }
    let (valor, sube) = meta(
        magnitud,
        t.valor_actual,
        t.proyectar(geologia::ma(ciclo_hasta)),
    );
    Some(Pregunta::Tendencia {
        magnitud,
        valor,
        ciclo_hasta,
        sentido: Some(match (sube, cara(planet)) {
            (true, true) => Sentido::Sube,
            (true, false) => Sentido::Debajo,
            (false, true) => Sentido::Baja,
            (false, false) => Sentido::Encima,
        }),
    })
}

/// Valor de la pregunta y si la tendencia sube: a medio camino entre el de hoy y el previsto. Si la tendencia
/// es casi plana, a un paso del de hoy, para no preguntar por el valor que ya se ve.
fn meta(m: Magnitud, actual: f64, previsto: f64) -> (f64, bool) {
    let previsto = match m {
        Magnitud::Temperatura => previsto.clamp(actual - MAX_GRADOS, actual + MAX_GRADOS),
        _ => previsto.max(actual / MAX_FACTOR).min(actual * MAX_FACTOR),
    };
    let sube = previsto > actual;
    let hoy = redondear(m, actual);
    let paso = match m {
        Magnitud::Co2 => 1.0,
        _ => 0.1,
    };
    let medio = redondear(m, (actual + previsto) / 2.0);
    let valor = if sube {
        medio.max(hoy + paso)
    } else {
        medio.min(hoy - paso)
    };
    (redondear(m, valor), sube)
}

/// ¿Se cumplió lo que preguntaba?
fn cumplida(m: Magnitud, valor: f64, sentido: Option<Sentido>, real: f64) -> bool {
    let Some(sentido) = sentido else {
        return real > valor;
    };
    // Se decide con el valor redondeado que enseña el informe.
    let real = redondear(m, real);
    match sentido {
        Sentido::Sube => real >= valor,
        Sentido::Baja => real <= valor,
        Sentido::Encima => real > valor,
        Sentido::Debajo => real < valor,
    }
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
            sentido,
        } if *ciclo_hasta <= cycles => {
            let real = magnitud.valor(actual);
            resueltas.push((p.clone(), cumplida(*magnitud, *valor, *sentido, real), real));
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
        .is_some_and(|p| matches!(&p.pregunta, Pregunta::Extincion { id: e, .. } if e == id))
    {
        planet.predicciones.abierta = None;
    }
    let mut resueltas = Vec::new();
    planet.predicciones.pendientes.retain(|p| match &p.pregunta {
        Pregunta::Extincion { id: e, umbral } if e == id => {
            resueltas.push((p.clone(), *umbral));
            false
        }
        _ => true,
    });
    let Some(perdida) = perdida else {
        return;
    };
    let cycles = planet.cycles;
    for (p, umbral) in resueltas {
        let resultado = match umbral {
            Some(u) => perdida.fraccion() > u as f64,
            None => perdida.mayoria_sobrevive(),
        };
        anotar(planet, cycles, p, resultado, perdida.fraccion());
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
                sentido: None,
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
                umbral: None,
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
    fn la_meta_sigue_la_tendencia() {
        assert_eq!(meta(Magnitud::Oxigeno, 20.0, 16.0), (18.0, false));
        assert_eq!(meta(Magnitud::Co2, 300.0, 500.0), (400.0, true));
        // Casi plana: un paso más allá de lo que se ve hoy
        assert_eq!(meta(Magnitud::Temperatura, 15.0, 15.02), (15.1, true));
        assert_eq!(meta(Magnitud::Temperatura, 15.0, 14.98), (14.9, false));
        // Una previsión disparada se recorta al doble
        assert_eq!(meta(Magnitud::Co2, 300.0, 1e6), (450.0, true));
        let c = |s, real| cumplida(Magnitud::Oxigeno, 18.0, Some(s), real);
        assert!(c(Sentido::Sube, 19.0) && !c(Sentido::Sube, 17.0));
        assert!(c(Sentido::Baja, 17.0) && !c(Sentido::Baja, 19.0));
        assert!(c(Sentido::Encima, 19.0) && !c(Sentido::Encima, 17.0));
        assert!(c(Sentido::Debajo, 17.0) && !c(Sentido::Debajo, 19.0));
        // El informe diría «18,0»: cuenta como llegar
        assert!(c(Sentido::Baja, 18.04) && !c(Sentido::Encima, 18.04));
    }

    #[test]
    fn extincion_con_umbral() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let id = AnimalId::from("trilobites").unwrap();
        planet.stat.animals.clear();
        planet.stat.animals.insert(id, 10.0);
        assert_eq!(umbral_extincion(&planet, 0.80), 72);
        assert_eq!(umbral_extincion(&planet, 0.96), 94);
        planet.stat.animals.insert(id, 11.0);
        assert_eq!(umbral_extincion(&planet, 0.80), 88);
        assert_eq!(umbral_extincion(&planet, 0.96), 98);
        planet.predicciones.pendientes = vec![Prediccion {
            pregunta: Pregunta::Extincion {
                id: "triasico".into(),
                umbral: Some(72),
            },
            ciclo_desde: 0,
            respuesta: Some(true),
        }];
        let perdida = Some(Perdida {
            perdidos: 80,
            antes: 100,
        });
        resolver_extincion(&mut planet, "triasico", perdida);
        assert_eq!(planet.predicciones.aciertos, 1);
    }

    /// Las preguntas guardadas antes no tenían `sentido` ni `umbral`.
    #[test]
    fn preguntas_de_partidas_anteriores() {
        #[derive(Serialize)]
        enum Vieja {
            Tendencia {
                magnitud: Magnitud,
                valor: f64,
                ciclo_hasta: u64,
            },
            Extincion {
                id: String,
            },
        }
        let vieja =
            |v: Vieja| rmp_serde::from_slice::<Pregunta>(&rmp_serde::to_vec(&v).unwrap()).unwrap();
        assert_eq!(
            vieja(Vieja::Tendencia {
                magnitud: Magnitud::Co2,
                valor: 300.0,
                ciclo_hasta: 100
            }),
            Pregunta::Tendencia {
                magnitud: Magnitud::Co2,
                valor: 300.0,
                ciclo_hasta: 100,
                sentido: None
            }
        );
        assert_eq!(
            vieja(Vieja::Extincion {
                id: "permico".into()
            }),
            Pregunta::Extincion {
                id: "permico".into(),
                umbral: None
            }
        );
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
            &sim,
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
            &sim,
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
