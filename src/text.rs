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
            ReportContent::EventExtincionCerca { id } => {
                let extincion = t!("geologia/extincion", id);
                (
                    Warn,
                    t!("geologia/report-extincion-cerca"; extincion = extincion),
                )
            }
            ReportContent::EventExtincion { id, perdidos } => {
                (Warn, texto_extincion(id, *perdidos))
            }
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

/// Fecha corta en millones de años, por ejemplo «−443,8 Ma» o «+12,5 Ma».
pub fn fecha_ma_corta(cycles: u64) -> String {
    let ma = crate::planet::geologia::ma(cycles);
    let signo = if ma < -0.025 {
        "−"
    } else if ma > 0.025 {
        "+"
    } else {
        ""
    };
    format!("{}{} Ma", signo, decimal_es(ma.abs()))
}

/// Fecha en millones de años redondeada, para la barra superior: «−334 Ma».
pub fn fecha_ma_barra(cycles: u64) -> String {
    let ma = crate::planet::geologia::ma(cycles).round();
    let signo = if ma < 0.0 {
        "−"
    } else if ma > 0.0 {
        "+"
    } else {
        ""
    };
    format!("{}{} Ma", signo, ma.abs())
}

fn fecha_ma(ma: f64) -> String {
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
        ReportContent::EventExtincionCerca { id } => {
            let extincion = t!("geologia/extincion", id);
            (
                t!("geologia/titulo-extincion-cerca"),
                format!(
                    "{}\n\n{}",
                    t!("geologia/report-extincion-cerca"; extincion = extincion),
                    t!("geologia/extincion-causa", id)
                ),
            )
        }
        ReportContent::EventExtincion { id, perdidos } => (
            mayuscula_inicial(&t!("geologia/extincion", id)),
            format!(
                "{}\n\n{}",
                texto_extincion(id, *perdidos),
                t!("geologia/extincion-consejo")
            ),
        ),
        other => {
            let report = crate::planet::Report {
                cycles: 0,
                content: other.clone(),
            };
            (String::new(), report.text().1)
        }
    }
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
