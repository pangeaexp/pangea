//! Pangea: Primera Ley de la Futúrica (Asimov): «lo que está ocurriendo continuará ocurriendo».
//!
//! Ajusta una tendencia a los últimos registros de la Historia y la prolonga hacia el futuro. La
//! proyección mira tan lejos hacia delante como la ventana mira hacia atrás. El tiempo se mide en
//! millones de años del reloj geológico, no en ciclos, porque en el Cuaternario los ciclos se
//! acortan.
//!
//! En cada capítulo de La Tierra se guardan las proyecciones de la temperatura, el CO₂ y el
//! oxígeno. Cuando llega su fecha, un informe dice si la tendencia se cumplió o qué la rompió.

use super::*;
use serde::{Deserialize, Serialize};
use strum::AsRefStr;

/// Registros de la Historia que se usan para ajustar la tendencia (un registro cada
/// `params.history.interval_cycles` ciclos).
pub const VENTANA: usize = 10;
/// Proyecciones guardadas como máximo (las más antiguas se descartan).
const MAX_GUARDADAS: usize = 12;
/// Diferencia relativa entre lo previsto y lo real por debajo de la cual la tendencia se cumplió.
const TOLERANCIA: f64 = 0.10;

/// Cómo cambia una magnitud: en línea recta, o en proporción (el CO₂ se multiplica, no se suma).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Escala {
    Lineal,
    Logaritmica,
}

/// Recta ajustada por mínimos cuadrados: y = valor + pendiente · (ma − ma_actual), con y en
/// logaritmo si la escala es logarítmica.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tendencia {
    /// Fecha del primer punto de la ventana
    pub ma_inicio: f64,
    pub ma_actual: f64,
    pub valor_actual: f64,
    pendiente: f64,
    escala: Escala,
}

impl Tendencia {
    /// Ajusta la tendencia a puntos (fecha en Ma, valor). Hacen falta al menos 3 puntos con fechas
    /// distintas; en escala logarítmica, todos los valores positivos.
    pub fn ajustar(puntos: &[(f64, f64)], escala: Escala) -> Option<Self> {
        if puntos.len() < 3 {
            return None;
        }
        let y = |v: f64| match escala {
            Escala::Lineal => Some(v),
            Escala::Logaritmica => (v > 0.0).then(|| v.ln()),
        };
        let pts: Vec<(f64, f64)> = puntos
            .iter()
            .map(|&(x, v)| Some((x, y(v)?)))
            .collect::<Option<_>>()?;
        let n = pts.len() as f64;
        let mx = pts.iter().map(|p| p.0).sum::<f64>() / n;
        let my = pts.iter().map(|p| p.1).sum::<f64>() / n;
        let sxx: f64 = pts.iter().map(|p| (p.0 - mx).powi(2)).sum();
        if sxx <= 0.0 || !sxx.is_finite() {
            return None;
        }
        let sxy: f64 = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
        let pendiente = sxy / sxx;
        let ma_actual = pts.iter().map(|p| p.0).fold(f64::MIN, f64::max);
        let ma_inicio = pts.iter().map(|p| p.0).fold(f64::MAX, f64::min);
        let actual = my + pendiente * (ma_actual - mx);
        let valor_actual = match escala {
            Escala::Lineal => actual,
            Escala::Logaritmica => actual.exp(),
        };
        Some(Self {
            ma_inicio,
            ma_actual,
            valor_actual,
            pendiente,
            escala,
        })
    }

    /// Fecha hasta la que se proyecta: tanto tiempo hacia delante como abarca la ventana hacia
    /// atrás. Se mide en tiempo y no en ciclos, porque en el Antropoceno los ciclos duran 25 años
    /// y después vuelven a durar 50.000.
    pub fn horizonte(&self) -> f64 {
        2.0 * self.ma_actual - self.ma_inicio
    }

    /// Valor que tendría la magnitud en la fecha `ma` si la tendencia sigue igual. Nunca negativo
    /// (todas las magnitudes de la Historia son cantidades o temperaturas en °C, que se proyectan
    /// en lineal y pueden bajar de cero: por eso solo se recorta en escala logarítmica, que ya es
    /// positiva, y en las cantidades se recorta fuera con `max(0.0)`).
    pub fn proyectar(&self, ma: f64) -> f64 {
        let dx = ma - self.ma_actual;
        match self.escala {
            Escala::Lineal => self.valor_actual + self.pendiente * dx,
            Escala::Logaritmica => (self.valor_actual.ln() + self.pendiente * dx).exp(),
        }
    }
}

/// Magnitudes que se proyectan en cada capítulo.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, AsRefStr)]
#[strum(serialize_all = "kebab-case")]
pub enum Magnitud {
    Temperatura,
    Co2,
    Oxigeno,
}

impl Magnitud {
    pub const TODAS: [Magnitud; 3] = [Magnitud::Temperatura, Magnitud::Co2, Magnitud::Oxigeno];

    pub fn escala(self) -> Escala {
        match self {
            Magnitud::Co2 => Escala::Logaritmica,
            _ => Escala::Lineal,
        }
    }

    /// Valor de un registro de la Historia en las unidades del informe: °C, ppm y % de O₂ (a 1 atm).
    pub fn valor(self, r: &Record) -> f64 {
        match self {
            Magnitud::Temperatura => (r.average_air_temp - KELVIN_CELSIUS) as f64,
            Magnitud::Co2 => r.p_co2 as f64 * 1e6,
            Magnitud::Oxigeno => r.p_o2 as f64 * 100.0,
        }
    }
}

/// Proyección hecha en un capítulo, para compararla con lo que pase.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Proyeccion {
    pub magnitud: Magnitud,
    pub ciclo_desde: u64,
    pub ciclo_hasta: u64,
    pub valor_desde: f64,
    pub previsto: f64,
}

/// Veredicto de una proyección al llegar su fecha.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Veredicto {
    Cumplida,
    Rota,
}

/// Puntos (fecha en Ma, valor) de los últimos `VENTANA` registros de la partida, del más antiguo
/// al más reciente. Solo registros de la partida (no los de la preparación del planeta).
pub fn puntos(planet: &Planet, params: &Params, valor: impl Fn(&Record) -> f64) -> Vec<(f64, f64)> {
    let paso = params.history.interval_cycles;
    let ultimo = planet.cycles - planet.cycles % paso;
    let mut v: Vec<(f64, f64)> = planet
        .stat
        .history()
        .iter()
        .take(VENTANA)
        .enumerate()
        .map_while(|(i, r)| {
            let ciclo = ultimo.checked_sub(i as u64 * paso)?;
            Some((geologia::ma(ciclo), valor(r)))
        })
        .collect();
    v.reverse();
    v
}

/// Primer ciclo con registro de la Historia en la fecha `ma` o después (y siempre después de
/// `ciclo`).
pub fn ciclo_hasta(ciclo: u64, ma: f64, params: &Params) -> u64 {
    let paso = params.history.interval_cycles;
    let c = geologia::ciclo_de(ma).max(ciclo + 1);
    c.div_ceil(paso) * paso
}

/// Guarda las proyecciones de las magnitudes de La Tierra al abrirse un capítulo.
pub fn guardar(planet: &mut Planet, params: &Params) {
    if !guardian::activo(planet) {
        return;
    }
    for m in Magnitud::TODAS {
        let pts = puntos(planet, params, |r| m.valor(r));
        let Some(t) = Tendencia::ajustar(&pts, m.escala()) else {
            continue;
        };
        let hasta = ciclo_hasta(planet.cycles, t.horizonte(), params);
        let mut previsto = t.proyectar(geologia::ma(hasta));
        if m != Magnitud::Temperatura {
            previsto = previsto.max(0.0);
        }
        planet
            .proyecciones
            .retain(|p| p.magnitud != m || p.ciclo_hasta != hasta);
        planet.proyecciones.push(Proyeccion {
            magnitud: m,
            ciclo_desde: planet.cycles,
            ciclo_hasta: hasta,
            valor_desde: t.valor_actual,
            previsto,
        });
    }
    let sobran = planet.proyecciones.len().saturating_sub(MAX_GUARDADAS);
    planet.proyecciones.drain(..sobran);
}

/// ¿Se cumplió la proyección? En temperatura, si lo real queda a menos de 1 °C de lo previsto;
/// en el resto, a menos de un `TOLERANCIA` (10 %) del valor.
pub fn veredicto(p: &Proyeccion, real: f64) -> Veredicto {
    let error = (real - p.previsto).abs();
    let margen = match p.magnitud {
        Magnitud::Temperatura => 1.0,
        _ => TOLERANCIA * p.previsto.abs().max(real.abs()),
    };
    if error <= margen {
        Veredicto::Cumplida
    } else {
        Veredicto::Rota
    }
}

/// Extinción ocurrida entre dos ciclos, la primera, si la hubo: la explicación más clara de una
/// tendencia rota.
pub fn extincion_entre(desde: u64, hasta: u64) -> Option<&'static str> {
    geologia::EXTINCIONES
        .iter()
        .find(|e| (desde..=hasta).contains(&geologia::ciclo_de(e.ma)))
        .map(|e| e.id)
}

/// Comprueba las proyecciones que llegan a su fecha y deja un informe de cada una.
pub fn advance(planet: &mut Planet, params: &Params) {
    if planet.proyecciones.is_empty() {
        return;
    }
    let cycles = planet.cycles;
    let Some(actual) = planet.stat.history().front() else {
        return;
    };
    // Solo se resuelven cuando hay un registro de su fecha.
    if cycles % params.history.interval_cycles != 0 {
        return;
    }
    let mut informes = Vec::new();
    planet.proyecciones.retain(|p| {
        if p.ciclo_hasta > cycles {
            return true;
        }
        let real = p.magnitud.valor(actual);
        let cumplida = veredicto(p, real) == Veredicto::Cumplida;
        informes.push(ReportContent::EventProyeccion {
            magnitud: p.magnitud,
            ciclo_desde: p.ciclo_desde,
            previsto: p.previsto as f32,
            real: real as f32,
            cumplida,
            extincion: if cumplida {
                None
            } else {
                extincion_entre(p.ciclo_desde, p.ciclo_hasta).map(String::from)
            },
        });
        false
    });
    for content in informes {
        planet.reports.append(cycles, content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cerca(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6 * b.abs().max(1.0)
    }

    #[test]
    fn recta_exacta() {
        let pts: Vec<_> = (0..10)
            .map(|i| (-10.0 + i as f64, 20.0 + 0.5 * i as f64))
            .collect();
        let t = Tendencia::ajustar(&pts, Escala::Lineal).unwrap();
        assert!(cerca(t.valor_actual, 24.5));
        assert!(cerca(t.proyectar(9.0), 29.5));
        assert!(cerca(t.horizonte(), 8.0));
    }

    #[test]
    fn co2_crece_en_proporcion() {
        // Se duplica cada millón de años
        let pts: Vec<_> = (0..10).map(|i| (i as f64, 280.0 * 2f64.powi(i))).collect();
        let t = Tendencia::ajustar(&pts, Escala::Logaritmica).unwrap();
        assert!(cerca(t.proyectar(10.0), 280.0 * 1024.0));
    }

    #[test]
    fn sin_datos_no_hay_tendencia() {
        assert!(Tendencia::ajustar(&[(0.0, 1.0), (1.0, 2.0)], Escala::Lineal).is_none());
        assert!(Tendencia::ajustar(&[(1.0, 1.0); 5], Escala::Lineal).is_none());
        assert!(
            Tendencia::ajustar(&[(0.0, 1.0), (1.0, 0.0), (2.0, 3.0)], Escala::Logaritmica)
                .is_none()
        );
    }

    #[test]
    fn fechas_desiguales() {
        // Ciclos que se acortan: lo que cuenta es la fecha, no el número de ciclo.
        let xs = [-3.0, -2.6, -2.5, -2.49, -2.48, -2.47];
        let pts: Vec<_> = xs.iter().map(|&x| (x, 10.0 - 2.0 * x)).collect();
        let t = Tendencia::ajustar(&pts, Escala::Lineal).unwrap();
        assert!(cerca(t.proyectar(0.0), 10.0));
    }

    #[test]
    fn veredictos() {
        let p = Proyeccion {
            magnitud: Magnitud::Co2,
            ciclo_desde: 0,
            ciclo_hasta: 1000,
            valor_desde: 1000.0,
            previsto: 2000.0,
        };
        assert_eq!(veredicto(&p, 2100.0), Veredicto::Cumplida);
        assert_eq!(veredicto(&p, 1000.0), Veredicto::Rota);
        let t = Proyeccion {
            magnitud: Magnitud::Temperatura,
            valor_desde: 20.0,
            previsto: 20.2,
            ..p
        };
        assert_eq!(veredicto(&t, 20.9), Veredicto::Cumplida);
        assert_eq!(veredicto(&t, 25.0), Veredicto::Rota);
    }

    #[test]
    fn extincion_del_permico_rompe_tendencias() {
        let desde = geologia::ciclo_de(-253.0);
        // La del Pérmico es la única entre −253 y −203 Ma
        assert_eq!(extincion_entre(desde, desde + 1000), Some("permico"));
        assert_eq!(extincion_entre(0, 10), None);
    }
}
