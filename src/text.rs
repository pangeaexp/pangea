use compact_str::format_compact;

use crate::planet::{Report, ReportContent};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WithUnitDisplay {
    Power(f32),
    Material(f32),
    GenePoint(f32),
}

impl std::fmt::Display for WithUnitDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        match *self {
            WithUnitDisplay::Power(value) => {
                write!(f, "{value}TW")
            }
            WithUnitDisplay::Material(value) => {
                if value < 1.0 {
                    write!(f, "{value}Mt")
                } else if value < 100000.0 {
                    write!(f, "{value:.0}Mt")
                } else {
                    write!(f, "{:.0}Gt", value / 1000.0)
                }
            }
            WithUnitDisplay::GenePoint(value) => {
                write!(f, "{value:.0}")
            }
        }
    }
}

impl Report {
    pub fn text(&self) -> (MsgStyle, String) {
        use MsgStyle::*;
        match &self.content {
            ReportContent::WarnHighTemp => (Warn, t!("report/warn-high-temp")),
            ReportContent::WarnLowTemp => (Warn, t!("report/warn-low-temp")),
            ReportContent::WarnLowOxygen => (Warn, t!("report/warn-low-oxygen")),
            ReportContent::WarnLowCarbonDioxide => (Warn, t!("report/warn-low-carbon-dioxide")),
            ReportContent::EventAnimalBorn { animal, .. } => {
                let animal = t!("animal", animal);
                (Notice, t!("report/animal-born"; animal = animal))
            }
            ReportContent::EventAchiveCivilization { animal, .. } => {
                let animal = t!("animal", animal);
                (Notice, t!("report/achive-civilization"; animal = animal))
            }
            ReportContent::EventCivilized { animal, .. } => {
                let animal = t!("animal", animal);
                (Notice, t!("report/civilized"; animal = animal))
            }
            ReportContent::EventCivAdvance { age, name, .. } => {
                let age = t!("age", age);
                (Notice, t!("report/civ-advance"; civ = name, age = age))
            }
            ReportContent::EventCivExtinct { name, .. } => {
                (Notice, t!("report/civ-extinct"; civ = name))
            }
            ReportContent::EventCivDecadence { name, .. } => {
                (Notice, t!("report/civ-decadence"; civ = name))
            }
            ReportContent::EventInterSpeciesWar { name_a, name_b, .. } => (
                Notice,
                t!("report/inter-species-war"; civ_a = name_a, civ_b = name_b),
            ),
            ReportContent::EventInterSpeciesWarCeased { name_a, name_b, .. } => (
                Notice,
                t!("report/inter-species-war-ceased"; civ_a = name_a, civ_b = name_b),
            ),
            ReportContent::EventNuclearWar { .. } => (Notice, t!("report/nuclear-war")),
            ReportContent::EventExodus { name, .. } => (Notice, t!("report/exodus"; civ = name)),
            ReportContent::EventExodusCompleted { name, .. } => {
                (Notice, t!("report/exodus-completed"; civ = name))
            }
            ReportContent::EventPeriodoNuevo { periodo } => {
                let periodo = t!("geologia/periodo", periodo);
                (Notice, t!("geologia/report-periodo"; periodo = periodo))
            }
            ReportContent::EventEraNueva { era, .. } => {
                let era = t!("geologia/era", era);
                (Notice, t!("geologia/report-era"; era = era))
            }
            ReportContent::EventExtincionCerca { id } => (Warn, texto_extincion_cerca(id)),
            ReportContent::EventExtincion { id, perdidos } => {
                (Warn, texto_extincion(id, *perdidos))
            }
            ReportContent::EventLleganHumanos { nombre, .. } => {
                (Notice, t!("geologia/report-humanos"; civ = nombre))
            }
            ReportContent::EventSinHumanos {} => (Warn, t!("geologia/report-sin-humanos")),
            ReportContent::EventPresenteSinIndustria { edad } => (
                Notice,
                t!("geologia/report-presente-sin-industria"; edad = t!("age", edad)),
            ),
            ReportContent::EventCalentamiento { grados } => (
                Warn,
                t!("geologia/report-calentamiento"; grados = format!("{:.1}", grados).replace('.', ",")),
            ),
            ReportContent::EventLogroMarte { logro } => {
                let id = format!("l{logro}");
                (
                    Notice,
                    t!("marte/report-logro"; logro = t!("marte/logro", &id)),
                )
            }
            ReportContent::EventProyeccion {
                magnitud,
                ciclo_desde,
                previsto,
                real,
                cumplida,
                extincion,
            } => {
                let ma_desde = crate::planet::geologia::ma(*ciclo_desde);
                let ma_hoy = crate::planet::geologia::ma(self.cycles);
                let tiempo = texto_tiempo(ma_hoy - ma_desde);
                let valor = |v: f32| valor_magnitud(*magnitud, v as f64);
                let magnitud = t!("futurica/magnitud", magnitud.as_ref());
                let texto = if *cumplida {
                    t!("futurica/report-cumplida"; tiempo = tiempo, previsto = valor(*previsto), magnitud = magnitud, real = valor(*real))
                } else if let Some(e) = extincion {
                    t!("futurica/report-rota-extincion"; tiempo = tiempo, previsto = valor(*previsto), magnitud = magnitud, real = valor(*real), extincion = t!("geologia/extincion", e))
                } else {
                    t!("futurica/report-rota"; tiempo = tiempo, previsto = valor(*previsto), magnitud = magnitud, real = valor(*real))
                };
                (Notice, texto)
            }
            ReportContent::EventPrediccion {
                pregunta,
                respuesta,
                acierto,
                real,
                aciertos,
                total,
            } => {
                use crate::planet::predicciones::Pregunta;
                let respuesta = si_no(*respuesta);
                let resultado = if *acierto {
                    t!("futurica/prediccion/acierto")
                } else {
                    t!("futurica/prediccion/fallo")
                };
                let texto = match pregunta {
                    Pregunta::Tendencia {
                        magnitud,
                        valor,
                        sentido,
                        ..
                    } => {
                        let clave = match sentido {
                            None => "report-tendencia".to_string(),
                            Some(s) => format!("report-{}", s.as_ref()),
                        };
                        t!(
                            "futurica/prediccion", clave;
                            magnitud = t!("futurica/magnitud-articulo", magnitud.as_ref()),
                            valor = valor_magnitud(*magnitud, *valor),
                            real = valor_magnitud(*magnitud, *real as f64),
                            respuesta = respuesta,
                            resultado = resultado,
                            aciertos = aciertos,
                            total = total
                        )
                    }
                    Pregunta::Extincion { id, umbral } => t!(
                        "futurica/prediccion", match umbral {
                            None => "report-extincion",
                            Some(_) => "report-perdida",
                        };
                        extincion = t!("geologia/extincion", id),
                        umbral = umbral.unwrap_or(50),
                        // Cerca del umbral el redondeo escondería quién acertó
                        real = if (real - umbral.unwrap_or(50) as f32).abs() < 0.5 {
                            format!("{real:.1}")
                        } else {
                            format!("{real:.0}")
                        },
                        respuesta = respuesta,
                        resultado = resultado,
                        aciertos = aciertos,
                        total = total
                    ),
                };
                (if *acierto { Notice } else { Warn }, texto)
            }
            ReportContent::EventEdadDetenida { edad } => {
                (Warn, t!("geologia/edad-detenida", edad.as_ref()))
            }
            ReportContent::EventSinCivilizacion {} => {
                (Warn, t!("geologia/report-sin-civilizacion"))
            }
            ReportContent::EventLinajeExtinto { animal } => (
                Notice,
                t!("geologia/report-linaje-extinto"; animal = t!("animal", animal)),
            ),
            ReportContent::EventLinajeContinua { animal } => (
                Notice,
                t!("geologia/report-linaje-continua"; animal = t!("animal", animal)),
            ),
            ReportContent::EventLinajeCortado { animal } => (
                Warn,
                t!("geologia/report-linaje-cortado"; animal = t!("animal", animal)),
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MsgStyle {
    Notice,
    Warn,
}

impl MsgStyle {
    pub fn icon(&self) -> &str {
        match self {
            MsgStyle::Notice => "ℹ",
            MsgStyle::Warn => "⚠",
        }
    }
}

pub fn format_float_1000(value: f32, precision: usize) -> compact_str::CompactString {
    if value > 1000.0 || precision == 0 {
        format_compact!("{:.0}", value)
    } else if value > 100.0 || precision == 1 {
        format_compact!("{:.1}", value)
    } else if value > 10.0 || precision == 2 {
        format_compact!("{:.2}", value)
    } else if value > 1.0 || precision == 3 {
        format_compact!("{:.3}", value)
    } else {
        format_compact!("{}", value)
    }
}

/// Fecha geológica de un ciclo, por ejemplo «hace 443,8 millones de años · Silúrico (Paleozoico)».
pub fn fecha_geologica(cycles: u64) -> String {
    let ma = crate::planet::geologia::ma(cycles);
    let periodo = crate::planet::geologia::periodo(ma);
    format!(
        "{} · {} ({})",
        fecha_ma(ma),
        t!("geologia/periodo", periodo.id),
        t!("geologia/era", periodo.era)
    )
}

/// Fecha corta en millones de años, por ejemplo «−443,8 Ma» o «+12,5 Ma». En los últimos y los
/// próximos 25.000 años, en años: «−5.300 años».
pub fn fecha_ma_corta(cycles: u64) -> String {
    let ma = crate::planet::geologia::ma(cycles);
    if let Some(anos) = fecha_en_anos(ma) {
        return anos;
    }
    format!("{}{} Ma", signo(ma), decimal_es(ma.abs()))
}

/// Fecha para la barra superior: «−334 Ma», con un decimal por debajo de 10 millones de años
/// («−2,6 Ma») y en años cerca del presente.
pub fn fecha_ma_barra(cycles: u64) -> String {
    let ma = crate::planet::geologia::ma(cycles);
    if let Some(anos) = fecha_en_anos(ma) {
        return anos;
    }
    if ma.abs() < 10.0 {
        format!("{}{} Ma", signo(ma), decimal_es(ma.abs()))
    } else {
        format!("{}{} Ma", signo(ma), ma.abs().round())
    }
}

fn signo(ma: f64) -> &'static str {
    if ma < 0.0 {
        "−"
    } else if ma > 0.0 {
        "+"
    } else {
        ""
    }
}

/// «−5.300 años» o «+120 años» si la fecha está a menos de 25.000 años del presente.
fn fecha_en_anos(ma: f64) -> Option<String> {
    (ma.abs() < 0.025).then(|| {
        let anos = (ma.abs() * 1e6).round() as u64;
        format!("{}{}", signo(ma), t!("geologia/anos"; n = miles_es(anos)))
    })
}

fn fecha_ma(ma: f64) -> String {
    if ma > 0.0 && ma < 0.025 {
        let anos = (ma * 1e6).round() as u64;
        return t!("geologia/dentro-de-anos"; anos = miles_es(anos));
    }
    if ma < 0.0 && ma > -0.025 {
        let anos = (-ma * 1e6).round() as u64;
        return t!("geologia/hace-anos"; anos = miles_es(anos));
    }
    if ma < -0.025 {
        t!("geologia/hace-ma"; ma = decimal_es(-ma))
    } else if ma > 0.025 {
        t!("geologia/dentro-de-ma"; ma = decimal_es(ma))
    } else {
        t!("geologia/presente")
    }
}

/// Número con una cifra decimal y coma decimal, como se escribe en español.
fn decimal_es(x: f64) -> String {
    format!("{x:.1}").replace('.', ",")
}

/// Título y texto del diálogo de un capítulo del reloj geológico.
pub fn capitulo(content: &ReportContent) -> (String, String) {
    match content {
        ReportContent::EventEraNueva { era, periodo } => {
            let nombre_era = t!("geologia/era", era);
            let nombre_periodo = t!("geologia/periodo", periodo);
            (
                t!("geologia/titulo-era"; era = nombre_era),
                format!(
                    "{}\n\n{}",
                    t!("geologia/era-texto", era),
                    t!("geologia/era-primer-periodo"; periodo = nombre_periodo)
                ),
            )
        }
        ReportContent::EventExtincionCerca { id } => (
            t!("geologia/titulo-extincion-cerca"),
            format!(
                "{}\n\n{}\n\n{}",
                texto_extincion_cerca(id),
                t!("geologia/extincion-causa", id),
                t!("geologia/extincion-refugios")
            ),
        ),
        ReportContent::EventExtincion { id, perdidos } => (
            mayuscula_inicial(&t!("geologia/extincion", id)),
            format!(
                "{}\n\n{}",
                texto_extincion(id, *perdidos),
                t!("geologia/extincion-consejo")
            ),
        ),
        ReportContent::EventLogroMarte { logro } => {
            let id = format!("l{logro}");
            let titulo = if *logro == crate::planet::marte::LOGRO_FINAL {
                t!("marte/titulo-victoria")
            } else {
                t!("marte/titulo-logro"; logro = t!("marte/logro", &id))
            };
            (titulo, t!("marte/logro-texto", &id))
        }
        other => {
            let report = crate::planet::Report {
                cycles: 0,
                content: other.clone(),
            };
            (String::new(), report.text().1)
        }
    }
}

/// «Dentro de 2 millones de años llega la …», con el tiempo que falta de verdad (en el
/// Antropoceno son años, no millones de años).
fn texto_extincion_cerca(id: &str) -> String {
    let extincion = t!("geologia/extincion", id);
    let falta = crate::planet::geologia::extincion(id)
        .map(crate::planet::geologia::ma_aviso)
        .unwrap_or(2.0);
    let tiempo = texto_tiempo(falta);
    t!("geologia/report-extincion-cerca"; extincion = extincion, tiempo = tiempo)
}

/// «2 millones de años» o «1.000 años».
pub fn texto_tiempo(ma: f64) -> String {
    if ma >= 1.0 {
        t!("geologia/millones-de-anos"; n = decimal_es_corto(ma))
    } else {
        t!("geologia/anos"; n = miles_es((ma * 1e6).round() as u64))
    }
}

fn si_no(b: bool) -> String {
    if b {
        t!("futurica/prediccion/si")
    } else {
        t!("futurica/prediccion/no")
    }
}

/// Texto de la pregunta de una predicción del guardián, para el diálogo del capítulo.
pub fn pregunta_prediccion(p: &crate::planet::predicciones::Prediccion) -> String {
    use crate::planet::predicciones::Pregunta;
    match &p.pregunta {
        Pregunta::Tendencia {
            magnitud,
            valor,
            ciclo_hasta,
            sentido,
        } => {
            let ma = crate::planet::geologia::ma;
            t!(
                "futurica/prediccion", sentido.as_ref().map_or("tendencia", |s| s.as_ref());
                tiempo = texto_tiempo(ma(*ciclo_hasta) - ma(p.ciclo_desde)),
                magnitud = t!("futurica/magnitud-articulo", magnitud.as_ref()),
                valor = valor_magnitud(*magnitud, *valor)
            )
        }
        Pregunta::Extincion { id, umbral } => t!(
            "futurica/prediccion", match umbral {
                None => "extincion",
                Some(_) => "perdida",
            };
            extincion = t!("geologia/extincion", id),
            umbral = umbral.unwrap_or(50)
        ),
    }
}

/// Frase de una señal lenta: «La temperatura media sube poco a poco: +0,4 °C en 900.000 años.»
pub fn texto_senal(s: &crate::planet::senales::Senal) -> String {
    use crate::planet::senales::Serie;
    use crate::planet::tendencia::Magnitud;
    let serie = match &s.serie {
        Serie::Magnitud(m) => mayuscula_inicial(&t!("futurica/magnitud-articulo", m.as_ref())),
        Serie::TemperaturaMar => t!("futurica/senales/temperatura-mar"),
        Serie::Lluvia => t!("futurica/senales/lluvia"),
        Serie::Biomasa => t!("futurica/senales/biomasa"),
        Serie::CarbonoEnterrado => t!("futurica/senales/carbono-enterrado"),
        Serie::Animal(id) => t!("futurica/senales/animal"; animal = t!("animal", id)),
        Serie::Civilizacion(id) => t!("futurica/senales/civilizacion"; animal = t!("animal", id)),
    };
    let c = s.cambio();
    let signo = if c > 0.0 { "+" } else { "−" };
    let cambio = match &s.serie {
        Serie::Magnitud(Magnitud::Temperatura) | Serie::TemperaturaMar => {
            format!("{signo}{} °C", decimal_es(c.abs()))
        }
        _ => format!("{signo}{} %", decimal_es_corto(c.abs() * 100.0)),
    };
    let verbo = if c > 0.0 {
        t!("futurica/senales/sube")
    } else {
        t!("futurica/senales/baja")
    };
    t!(
        "futurica/senales/frase";
        serie = serie,
        verbo = verbo,
        cambio = cambio,
        tiempo = texto_tiempo(s.ma)
    )
}

/// «Sí» o «No», para la respuesta guardada de una predicción.
pub fn respuesta_prediccion(b: bool) -> String {
    si_no(b)
}

/// Valor de una magnitud de la Primera Ley: «21,3 °C», «1.250 ppm», «18,5 %».
fn valor_magnitud(m: crate::planet::tendencia::Magnitud, v: f64) -> String {
    use crate::planet::tendencia::Magnitud;
    match m {
        Magnitud::Temperatura => format!("{} °C", decimal_es(v)),
        Magnitud::Co2 => format!("{} ppm", miles_es(v.max(0.0).round() as u64)),
        Magnitud::Oxigeno => format!("{} %", decimal_es(v)),
    }
}

/// Número sin decimales si es entero: «2» o «2,5».
fn decimal_es_corto(x: f64) -> String {
    if (x - x.round()).abs() < 0.05 {
        format!("{}", x.round())
    } else {
        decimal_es(x)
    }
}

/// Entero con punto de millares: «10.000».
fn miles_es(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

fn texto_extincion(id: &str, perdidos: Option<u32>) -> String {
    let extincion = t!("geologia/extincion", id);
    match perdidos {
        Some(perdidos) => {
            t!("geologia/report-extincion"; extincion = extincion, perdidos = perdidos)
        }
        None => t!("geologia/report-extincion-sin-animales"; extincion = extincion),
    }
}

fn mayuscula_inicial(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(primera) => primera.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
