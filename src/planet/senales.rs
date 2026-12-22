//! Pangea: Segunda Ley de la Futúrica (Asimov): «considera seriamente lo obvio, porque pocos lo
//! verán».
//!
//! En cada capítulo de La Tierra se buscan las señales lentas: magnitudes que llevan los últimos
//! registros de la Historia cambiando poco a poco y siempre en el mismo sentido, sin saltos que
//! hayan llamado la atención. El diálogo del capítulo muestra las tres más claras en tono
//! tranquilo, y la pregunta del guardián se fija en ellas (ver `predicciones`). Una señal que se
//! acaba de enseñar no se repite en los capítulos siguientes, salvo si la pregunta trata de ella.
//!
//! Las poblaciones de animales no están en la Historia (que se guarda con 101 registros), así que
//! se apuntan aparte solo los últimos `tendencia::VENTANA` registros en `Planet.poblaciones`.

use super::tendencia::{self, Magnitud};
use super::*;
use serde::{Deserialize, Serialize};

/// Señales que se muestran en cada capítulo.
pub const MAX_SENALES: usize = 3;
/// Puntos mínimos para hablar de una señal.
const MIN_PUNTOS: usize = 6;
/// Ningún registro puede explicar más de esta parte del cambio total: si no, es un salto.
const MAX_SALTO: f64 = 0.4;
/// Constancia mínima (cambio total entre la raíz de la suma de cuadrados de los pasos, dividido
/// entre su máximo, √pasos): 1 si todos los pasos van en el mismo sentido y son iguales.
const MIN_CONSTANCIA: f64 = 0.7;
/// Una bajada relativa mayor que esta ya no es silenciosa: llama la atención por sí misma.
const MAX_BAJADA: f64 = 0.6;
/// Ni una subida mayor que esta (por ejemplo, la fauna que se recupera tras una extinción).
const MAX_SUBIDA: f64 = 1.5;
/// Cambio en °C a partir del cual una temperatura ya no cambia en silencio.
const MAX_GRADOS: f64 = 6.0;
/// Fuerza máxima: por encima, todas las señales cuentan igual y decide la constancia.
const MAX_FUERZA: f64 = 4.0;
/// Animales que se muestran como mucho en un capítulo.
const MAX_ANIMALES: usize = 2;
/// Ciclos que tarda una señal ya enseñada en poder salir otra vez.
const CICLOS_SIN_REPETIR: u64 = 200;

/// Lo que puede cambiar en silencio.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Serie {
    Magnitud(Magnitud),
    TemperaturaMar,
    Lluvia,
    Biomasa,
    CarbonoEnterrado,
    Animal(AnimalId),
    Civilizacion(AnimalId),
}

impl Serie {
    /// ¿Cuentan lo mismo? La temperatura del aire y la del mar van juntas.
    fn equivale(&self, otra: &Serie) -> bool {
        let temperatura = |s: &Serie| {
            matches!(
                s,
                Serie::Magnitud(Magnitud::Temperatura) | Serie::TemperaturaMar
            )
        };
        self == otra || (temperatura(self) && temperatura(otra))
    }

    /// Cambio mínimo para que cuente: absoluto en las temperaturas (°C), relativo en el resto.
    fn umbral(&self) -> (f64, bool) {
        match self {
            Serie::Magnitud(Magnitud::Temperatura) | Serie::TemperaturaMar => (0.3, false),
            Serie::Magnitud(Magnitud::Co2) => (0.08, true),
            Serie::Animal(_) | Serie::Civilizacion(_) => (0.1, true),
            _ => (0.04, true),
        }
    }

    /// Valor de la serie en un registro, si lo tiene.
    fn valor(&self, r: &Record) -> Option<f64> {
        Some(match self {
            Serie::Magnitud(m) => m.valor(r),
            Serie::TemperaturaMar => (r.average_sea_temp - KELVIN_CELSIUS) as f64,
            Serie::Lluvia => r.average_rainfall as f64,
            Serie::Biomasa => r.biomass as f64,
            Serie::CarbonoEnterrado => r.buried_carbon as f64,
            Serie::Civilizacion(id) => *r.pop.get(id)? as f64,
            Serie::Animal(_) => return None,
        })
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Senal {
    pub serie: Serie,
    pub desde: f64,
    pub hasta: f64,
    /// Tiempo que abarca, en millones de años.
    pub ma: f64,
    /// Cambio dividido entre el umbral (cuántas veces supera lo mínimo), hasta `MAX_FUERZA`.
    pub fuerza: f64,
    /// 1 si todos los pasos son iguales y van en el mismo sentido.
    pub constancia: f64,
}

impl Senal {
    /// Cambio relativo (o en °C / puntos, según la serie).
    pub fn cambio(&self) -> f64 {
        let (_, relativo) = self.serie.umbral();
        if relativo {
            (self.hasta - self.desde) / self.desde.abs()
        } else {
            self.hasta - self.desde
        }
    }
}

/// Una señal enseñada en un capítulo.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct SenalVista {
    pub serie: Serie,
    pub sube: bool,
    pub ciclo: u64,
}

impl SenalVista {
    fn es(&self, s: &Senal) -> bool {
        self.serie.equivale(&s.serie) && self.sube == (s.cambio() > 0.0)
    }
}

/// Decide qué señales enseña el capítulo que se acaba de abrir y las apunta. Va después de
/// `predicciones::plantear`.
pub fn anotar_vistas(planet: &mut Planet, params: &Params) {
    let ciclo = planet.cycles;
    // Primero se quitan las repetidas y después se eligen las más claras, para que una señal nueva
    // ocupe el sitio de una ya enseñada.
    let nuevas = seleccionar(sin_repetir(
        candidatas(planet, params),
        &planet.senales_vistas,
        planet.predicciones.abierta.as_ref().map(|p| &p.pregunta),
        ciclo,
    ));
    planet
        .senales_vistas
        .retain(|v| ciclo.saturating_sub(v.ciclo) < CICLOS_SIN_REPETIR);
    planet
        .senales_vistas
        .extend(nuevas.into_iter().map(|s| SenalVista {
            sube: s.cambio() > 0.0,
            serie: s.serie,
            ciclo,
        }));
}

fn sin_repetir(
    senales: Vec<Senal>,
    vistas: &[SenalVista],
    pregunta: Option<&predicciones::Pregunta>,
    ciclo: u64,
) -> Vec<Senal> {
    senales
        .into_iter()
        .filter(|s| {
            let preguntada = matches!(
                (pregunta, &s.serie),
                (Some(predicciones::Pregunta::Tendencia { magnitud, .. }), Serie::Magnitud(m))
                    if magnitud == m
            );
            let reciente = vistas
                .iter()
                .any(|v| v.es(s) && ciclo.saturating_sub(v.ciclo) < CICLOS_SIN_REPETIR);
            preguntada || !reciente
        })
        .collect()
}

/// Las señales que enseña el diálogo del capítulo de este ciclo.
pub fn del_capitulo(planet: &Planet, params: &Params) -> Vec<Senal> {
    let mut senales = candidatas(planet, params);
    senales.retain(|s| {
        planet
            .senales_vistas
            .iter()
            .any(|v| v.ciclo == planet.cycles && v.serie == s.serie)
    });
    senales
}

/// Apunta las poblaciones de animales del ciclo junto a la Historia. Va después de
/// `stat::record_stats`.
pub fn registrar(planet: &mut Planet, params: &Params) {
    if !guardian::activo(planet) || planet.cycles % params.history.interval_cycles != 0 {
        return;
    }
    let mut pob: Vec<(AnimalId, f32)> = planet
        .stat
        .animals
        .iter()
        .filter(|(_, n)| **n > 0.0)
        .map(|(id, n)| (*id, *n))
        .collect();
    pob.sort_by_key(|p| p.0);
    planet.poblaciones.push_front(pob);
    planet.poblaciones.truncate(tendencia::VENTANA);
}

/// Mide una serie (fecha en Ma, valor), del registro más antiguo al más reciente.
fn medir(serie: Serie, puntos: &[(f64, f64)]) -> Option<Senal> {
    if puntos.len() < MIN_PUNTOS {
        return None;
    }
    let (ma0, desde) = puntos[0];
    let (ma1, hasta) = *puntos.last()?;
    let total = hasta - desde;
    let pasos: Vec<f64> = puntos.windows(2).map(|w| w[1].1 - w[0].1).collect();
    let suma2: f64 = pasos.iter().map(|d| d * d).sum();
    if total == 0.0 || !suma2.is_finite() || suma2 <= 0.0 {
        return None;
    }
    let constancia = total.abs() / suma2.sqrt() / (pasos.len() as f64).sqrt();
    let salto = pasos.iter().fold(0.0f64, |m, d| m.max(d.abs()));
    let (umbral, relativo) = serie.umbral();
    let tamano = if relativo {
        if desde <= 0.0 || hasta <= 0.0 {
            return None; // aparece o desaparece: eso no es una señal lenta
        }
        let r = total / desde;
        if !(-MAX_BAJADA..=MAX_SUBIDA).contains(&r) {
            return None;
        }
        r.abs()
    } else {
        if total.abs() > MAX_GRADOS {
            return None;
        }
        total.abs()
    };
    (constancia >= MIN_CONSTANCIA && salto <= MAX_SALTO * total.abs() && tamano >= umbral).then(
        || Senal {
            serie,
            desde,
            hasta,
            ma: ma1 - ma0,
            fuerza: (tamano / umbral).min(MAX_FUERZA),
            constancia,
        },
    )
}

/// Las señales lentas de ahora, de la más clara a la menos (como mucho `MAX_SENALES`). Solo en
/// La Tierra.
pub fn buscar(planet: &Planet, params: &Params) -> Vec<Senal> {
    seleccionar(candidatas(planet, params))
}

/// Todas las señales lentas de ahora, de la más clara a la menos.
fn candidatas(planet: &Planet, params: &Params) -> Vec<Senal> {
    if !guardian::activo(planet) {
        return Vec::new();
    }
    let mut series: Vec<Serie> = Magnitud::TODAS.iter().map(|m| Serie::Magnitud(*m)).collect();
    series.extend([
        Serie::TemperaturaMar,
        Serie::Lluvia,
        Serie::Biomasa,
        Serie::CarbonoEnterrado,
    ]);
    if let Some(r) = planet.stat.history().front() {
        let mut civs: Vec<AnimalId> = r.pop.keys().copied().collect();
        civs.sort();
        series.extend(civs.into_iter().map(Serie::Civilizacion));
    }
    let mut senales: Vec<Senal> = series
        .into_iter()
        .filter_map(|s| {
            let pts = puntos_completos(planet, params, |r| s.valor(r))?;
            medir(s, &pts)
        })
        .collect();

    // Animales: desde las poblaciones apuntadas aparte.
    let fechas = tendencia::puntos(planet, params, |_| 0.0);
    let n = fechas.len().min(planet.poblaciones.len());
    if let Some(actuales) = planet.poblaciones.front() {
        for (id, _) in actuales {
            let pts: Option<Vec<(f64, f64)>> = (0..n)
                .rev()
                .map(|i| {
                    let pob = &planet.poblaciones[i];
                    let j = pob.binary_search_by(|p| p.0.cmp(id)).ok()?;
                    Some((fechas[fechas.len() - 1 - i].0, pob[j].1 as f64))
                })
                .collect();
            if let Some(s) = pts.and_then(|pts| medir(Serie::Animal(*id), &pts)) {
                senales.push(s);
            }
        }
    }

    senales.sort_by(|a, b| {
        (b.fuerza, b.constancia)
            .partial_cmp(&(a.fuerza, a.constancia))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    senales
}

/// Las `MAX_SENALES` primeras, con variedad.
fn seleccionar(mut senales: Vec<Senal>) -> Vec<Senal> {
    // Variedad: una sola temperatura (la del aire y la del mar van juntas) y pocos animales.
    let mut temperatura = false;
    let mut animales = 0;
    senales.retain(|s| match s.serie {
        Serie::Magnitud(Magnitud::Temperatura) | Serie::TemperaturaMar => {
            !std::mem::replace(&mut temperatura, true)
        }
        Serie::Animal(_) => {
            animales += 1;
            animales <= MAX_ANIMALES
        }
        _ => true,
    });
    senales.truncate(MAX_SENALES);
    senales
}

/// Como `tendencia::puntos`, pero solo si la serie tiene valor en todos los registros.
fn puntos_completos(
    planet: &Planet,
    params: &Params,
    valor: impl Fn(&Record) -> Option<f64>,
) -> Option<Vec<(f64, f64)>> {
    let falta = std::cell::Cell::new(false);
    let pts = tendencia::puntos(planet, params, |r| {
        valor(r).unwrap_or_else(|| {
            falta.set(true);
            0.0
        })
    });
    (!falta.get()).then_some(pts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serie(f: impl Fn(f64) -> f64) -> Vec<(f64, f64)> {
        (0..10).map(|i| (i as f64 * 0.1, f(i as f64))).collect()
    }

    #[test]
    fn deriva_constante_es_senal() {
        // La biomasa baja un 1 % por registro: 9 % en 0,9 Ma
        let s = medir(Serie::Biomasa, &serie(|i| 100.0 - i)).unwrap();
        assert!((s.cambio() + 0.09).abs() < 1e-9);
        assert!((s.ma - 0.9).abs() < 1e-9);
    }

    #[test]
    fn ruido_salto_y_cambios_pequenos_no_son_senal() {
        // Sube y baja
        assert!(medir(Serie::Lluvia, &serie(|i| 100.0 + 8.0 * (i % 2.0))).is_none());
        // Un salto en un solo registro
        assert!(
            medir(
                Serie::Lluvia,
                &serie(|i| if i < 9.0 { 100.0 } else { 120.0 })
            )
            .is_none()
        );
        // Constante pero muy pequeño
        assert!(medir(Serie::Lluvia, &serie(|i| 100.0 + 0.1 * i)).is_none());
        // Demasiado grande: ya no es silencioso
        assert!(medir(Serie::Lluvia, &serie(|i| 100.0 - 10.0 * i)).is_none());
        assert!(medir(Serie::Lluvia, &serie(|i| 10.0 + 10.0 * i)).is_none());
        assert!(medir(Serie::Lluvia, &serie(|i| 100.0 + 10.0 * i)).is_some());
        // Temperaturas en °C absolutos
        assert!(
            medir(
                Serie::Magnitud(Magnitud::Temperatura),
                &serie(|i| 15.0 + 0.05 * i)
            )
            .is_some()
        );
        // Pocos puntos
        assert!(medir(Serie::Biomasa, &serie(|i| 100.0 - i)[..4]).is_none());
    }

    #[test]
    fn una_senal_reciente_no_se_repite() {
        let mar = || medir(Serie::TemperaturaMar, &serie(|i| 20.0 - 0.1 * i)).unwrap();
        let aire = |p: f64| {
            medir(
                Serie::Magnitud(Magnitud::Temperatura),
                &serie(|i| 20.0 + p * i),
            )
            .unwrap()
        };
        assert_eq!(sin_repetir(vec![mar()], &[], None, 1000).len(), 1);
        let vistas = [SenalVista {
            serie: Serie::TemperaturaMar,
            sube: false,
            ciclo: 1000,
        }];
        // La del aire cuenta como la del mar, salvo que cambie de sentido o pase el tiempo
        assert!(sin_repetir(vec![aire(-0.1)], &vistas, None, 1040).is_empty());
        assert_eq!(sin_repetir(vec![aire(0.1)], &vistas, None, 1040).len(), 1);
        assert_eq!(sin_repetir(vec![aire(-0.1)], &vistas, None, 1200).len(), 1);
        // Ni si la pregunta del capítulo trata de ella
        let pregunta = predicciones::Pregunta::Tendencia {
            magnitud: Magnitud::Temperatura,
            valor: 18.0,
            ciclo_hasta: 2000,
            sentido: Some(predicciones::Sentido::Baja),
        };
        assert_eq!(
            sin_repetir(vec![aire(-0.1)], &vistas, Some(&pregunta), 1040).len(),
            1
        );
    }

    #[test]
    fn una_senal_nueva_ocupa_el_sitio_de_las_repetidas() {
        let s = |serie_: Serie| medir(serie_, &serie(|i| 100.0 + 5.0 * i)).unwrap();
        let todas = || {
            vec![
                s(Serie::Magnitud(Magnitud::Co2)),
                s(Serie::Biomasa),
                s(Serie::Lluvia),
                s(Serie::CarbonoEnterrado),
            ]
        };
        let vistas: Vec<SenalVista> = seleccionar(todas())
            .into_iter()
            .map(|s| SenalVista {
                serie: s.serie,
                sube: true,
                ciclo: 1000,
            })
            .collect();
        assert_eq!(vistas.len(), MAX_SENALES);
        let nuevas = seleccionar(sin_repetir(todas(), &vistas, None, 1040));
        assert_eq!(nuevas.len(), 1);
        assert_eq!(nuevas[0].serie, Serie::CarbonoEnterrado);
    }

    #[test]
    fn senales_en_la_tierra() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(super::super::deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        while planet.cycles < 1200 {
            planet.advance(&mut sim, &params);
        }
        assert_eq!(planet.poblaciones.len(), tendencia::VENTANA);
        let senales = buscar(&planet, &params);
        assert!(senales.len() <= MAX_SENALES);
        assert!(senales.windows(2).all(|w| w[0].fuerza >= w[1].fuerza));
    }
}
