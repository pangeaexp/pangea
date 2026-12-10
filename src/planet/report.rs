use geom::Coords;
use serde::{Deserialize, Serialize};

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::mem::discriminant;

use super::{AnimalId, CivilizationAge};

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Reports {
    count: Reverse<u64>,
    reports: BTreeMap<Reverse<u64>, Report>,
    persistent_warns: Vec<Report>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    pub cycles: u64,
    pub content: ReportContent,
}

impl Reports {
    pub fn append(&mut self, cycles: u64, content: ReportContent) {
        self.count = Reverse(self.count.0.wrapping_add(1));
        self.reports.insert(self.count, Report { cycles, content });
    }

    pub fn iter(&self) -> impl Iterator<Item = &Report> {
        ReportIter {
            reports: self.reports.values().peekable(),
            persistent_warn_reports: self.persistent_warns.iter().peekable(),
        }
    }

    pub fn n_reports(&self) -> usize {
        self.reports.len() + self.persistent_warns.len()
    }

    pub fn append_persitent_warn(&mut self, cycles: u64, content: ReportContent) {
        let new_report = Report { cycles, content };
        if let Some(report) = self
            .persistent_warns
            .iter_mut()
            .find(|report| report.content == new_report.content)
        {
            if new_report.cycles - report.cycles > 1000 {
                *report = new_report;
            }
        } else {
            self.persistent_warns.push(new_report);
        }
    }

    pub fn remove_persitent_warn(&mut self, target: &ReportContent) {
        self.persistent_warns
            .retain(|report| discriminant(&report.content) != discriminant(target));
    }

    pub fn remove_outdated(&mut self, cycles: u64, span: u64) {
        self.reports.retain(|_, report| {
            if report.content.remove_by_cycle_progress() {
                report.cycles + span > cycles
            } else {
                true
            }
        });
    }
}

struct ReportIter<'a> {
    reports: std::iter::Peekable<std::collections::btree_map::Values<'a, Reverse<u64>, Report>>,
    persistent_warn_reports: std::iter::Peekable<std::slice::Iter<'a, Report>>,
}

impl<'a> Iterator for ReportIter<'a> {
    type Item = &'a Report;

    fn next(&mut self) -> Option<Self::Item> {
        match (self.reports.peek(), self.persistent_warn_reports.peek()) {
            (Some(report), Some(temp_report)) => {
                if report.cycles > temp_report.cycles {
                    self.reports.next()
                } else {
                    self.persistent_warn_reports.next()
                }
            }
            (Some(_), None) => self.reports.next(),
            (None, Some(_)) => self.persistent_warn_reports.next(),
            (None, None) => None,
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum ReportContent {
    WarnHighTemp,
    WarnLowTemp,
    WarnLowOxygen,
    WarnLowCarbonDioxide,
    EventAnimalBorn {
        pos: Coords,
        animal: AnimalId,
    },
    EventAchiveCivilization {
        pos: Coords,
        animal: AnimalId,
    },
    EventCivilized {
        pos: Coords,
        animal: AnimalId,
    },
    EventCivAdvance {
        pos: Coords,
        id: AnimalId,
        name: String,
        age: CivilizationAge,
    },
    EventCivExtinct {
        id: AnimalId,
        name: String,
    },
    EventCivDecadence {
        pos: Coords,
        id: AnimalId,
        name: String,
    },
    EventNuclearWar {},
    EventInterSpeciesWar {
        id_a: AnimalId,
        id_b: AnimalId,
        name_a: String,
        name_b: String,
    },
    EventInterSpeciesWarCeased {
        id_a: AnimalId,
        id_b: AnimalId,
        name_a: String,
        name_b: String,
    },
    EventExodus {
        id: AnimalId,
        name: String,
    },
    EventExodusCompleted {
        id: AnimalId,
        name: String,
    },
    // Pangea: reloj geológico. Van al final para que las partidas guardadas sigan cargando.
    EventPeriodoNuevo {
        periodo: String,
    },
    EventEraNueva {
        era: String,
        periodo: String,
    },
    EventExtincionCerca {
        id: String,
    },
    EventExtincion {
        id: String,
        /// Porcentaje de poblaciones de animales perdidas; None si no había animales
        perdidos: Option<u32>,
    },
    // Pangea: Antropoceno. También al final.
    EventLleganHumanos {
        id: AnimalId,
        nombre: String,
    },
    EventLinajeExtinto {
        animal: AnimalId,
    },
    EventSinCivilizacion {},
    // Pangea: árbol evolutivo. También al final.
    EventLinajeContinua {
        animal: AnimalId,
    },
    EventLinajeCortado {
        animal: AnimalId,
    },
    EventSinHumanos {},
    EventPresenteSinIndustria {
        edad: CivilizationAge,
    },
    // Pangea: Antropoceno. También al final.
    EventCalentamiento {
        grados: f32,
    },
    // Pangea: programa de Marte. También al final.
    EventLogroMarte {
        logro: u8,
    },
    // Pangea: un hito de la civilización se retrasa por una condición natural. También al final.
    EventEdadDetenida {
        edad: CivilizationAge,
    },
    // Pangea: Primera Ley de la Futúrica, una proyección llega a su fecha. También al final.
    EventProyeccion {
        magnitud: super::tendencia::Magnitud,
        ciclo_desde: u64,
        previsto: f32,
        real: f32,
        cumplida: bool,
        extincion: Option<String>,
    },
    // Pangea: se resuelve una predicción del guardián. También al final.
    EventPrediccion {
        pregunta: super::predicciones::Pregunta,
        respuesta: bool,
        acierto: bool,
        /// Valor real de la magnitud, o porcentaje de poblaciones perdidas en una extinción
        real: f32,
        aciertos: u32,
        total: u32,
    },
}

impl ReportContent {
    pub fn remove_by_cycle_progress(&self) -> bool {
        !matches!(
            self,
            Self::WarnHighTemp
                | Self::WarnLowTemp
                | Self::WarnLowOxygen
                | Self::WarnLowCarbonDioxide
        )
    }

    pub fn pos(&self) -> Option<Coords> {
        match self {
            Self::EventAnimalBorn { pos, .. }
            | Self::EventAchiveCivilization { pos, .. }
            | Self::EventCivilized { pos, .. }
            | Self::EventCivAdvance { pos, .. }
            | Self::EventCivDecadence { pos, .. } => Some(*pos),
            _ => None,
        }
    }
}
