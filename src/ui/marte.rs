//! Pangea: panel del programa de Marte (solo en La Tierra). Solo muestra: el guardián no puede
//! intervenir en el programa.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use super::WindowsOpenState;
use crate::planet::{CivilizationAge, Planet, marte};
use crate::screen::OccupiedScreenSpace;

const ANCHO: f32 = 330.0;
const ALTO: f32 = 420.0;

pub fn marte_window(
    mut egui_ctxs: EguiContexts,
    mut occupied_screen_space: ResMut<OccupiedScreenSpace>,
    mut wos: ResMut<WindowsOpenState>,
    planet: Res<Planet>,
) {
    if !wos.marte {
        return;
    }
    if !crate::planet::guardian::activo(&planet) {
        wos.marte = false;
        return;
    }
    let m = &planet.marte;
    let rect = egui::Window::new("marte-window")
        .anchor(
            egui::Align2::LEFT_TOP,
            [
                occupied_screen_space.tools_expander_width,
                occupied_screen_space.toolbar_height,
            ],
        )
        .title_bar(false)
        .default_width(ANCHO)
        .max_width(ANCHO)
        .max_height(ALTO)
        .vscroll(true)
        .show(egui_ctxs.ctx_mut(), |ui| {
            ui.set_max_width(ANCHO);
            ui.horizontal(|ui| {
                if ui.button("◀").clicked() {
                    wos.marte = false;
                }
                ui.heading(t!("marte/titulo"));
            });
            ui.separator();
            ui.label(t!("marte/intro"));
            ui.separator();

            ui.strong(t!("marte/estado"));
            let fila = |ui: &mut egui::Ui, nombre: String, valor: String| {
                ui.label(format!("{nombre}: {valor}"));
            };
            fila(
                ui,
                t!("marte/temperatura"),
                format!("{} °C", coma(m.temperatura(), 0)),
            );
            fila(
                ui,
                t!("marte/presion"),
                format!("{} mbar", coma(m.presion, 1)),
            );
            fila(
                ui,
                t!("marte/agua"),
                if m.agua_liquida() {
                    t!("marte/agua-si")
                } else {
                    t!("marte/agua-no")
                },
            );
            fila(
                ui,
                t!("marte/vida"),
                if m.vida > 0.0 {
                    t!("marte/vida-si"; pct = coma(m.vida * 100.0, 0))
                } else {
                    t!("marte/vida-no")
                },
            );
            if m.tiene(marte::LOGRO_FINAL) {
                fila(
                    ui,
                    t!("marte/oxigeno"),
                    t!("marte/oxigeno-progreso"; pct = coma(m.progreso_oxigeno() * 100.0, 1)),
                );
            }
            if m.calentando() {
                ui.label(t!("marte/nanovarillas"));
            }
            ui.separator();

            ui.strong(t!("marte/logros"));
            let espaciales: u32 = planet
                .civs
                .values()
                .map(|c| c.total_settlement[CivilizationAge::EarlySpace as usize])
                .sum();
            let siguiente = m.siguiente();
            for n in 1..=marte::LOGROS {
                let id = format!("l{n}");
                let nombre = t!("marte/logro", &id);
                ui.horizontal(|ui| {
                    let marca = if m.tiene(n) { "✔" } else { "○" };
                    ui.label(format!("{marca} {n}. {}", mayuscula(&nombre)));
                });
                if m.tiene(n) {
                    ui.small(t!("marte/cumplido"; fecha = fecha(m.fechas[n as usize - 1])));
                } else if siguiente == Some(n) || (n == 2 && !m.tiene(2)) {
                    ui.small(condicion(&planet, n, espaciales));
                }
            }
            if m.tiene(3) && espaciales == 0 {
                ui.separator();
                ui.colored_label(
                    egui::Color32::from_rgb(230, 160, 60),
                    t!("marte/sin-programa"),
                );
            }
            ui.separator();
            ui.small(t!("marte/fuentes"));
        })
        .unwrap()
        .response
        .rect;
    occupied_screen_space.push_egui_window_rect(rect);
}

/// Texto de lo que falta para el logro n.
fn condicion(planet: &Planet, n: u8, espaciales: u32) -> String {
    let m = &planet.marte;
    match n {
        1 => t!(
            "marte/condicion-1";
            limpia = coma(planet.carbono_humano.limpia * 100.0, 0),
            estable = if m.ciclos_estable >= 4 {
                t!("marte/estable-si")
            } else {
                t!("marte/estable-no")
            }
        ),
        2 => t!("marte/condicion-2"; n = espaciales, anos = coma(m.anos_espacio, 0)),
        3 => t!("marte/condicion-3"; anos = coma(m.anos_base, 0)),
        4 => t!(
            "marte/condicion-4";
            grados = coma(m.calor, 1),
            produccion = coma(m.produccion * 100.0, 0)
        ),
        5 => t!("marte/condicion-5"; anos = coma(m.anos_agua, 0)),
        _ => t!("marte/condicion-6"; pct = coma(m.progreso_oxigeno() * 100.0, 1)),
    }
}

/// «+225 años», «el presente» o «+0,1 Ma», como en la barra superior.
fn fecha(cycles: u64) -> String {
    if crate::planet::geologia::ma(cycles) == 0.0 {
        t!("marte/presente")
    } else {
        crate::text::fecha_ma_barra(cycles)
    }
}

fn coma(x: f32, decimales: usize) -> String {
    format!("{x:.decimales$}").replace('.', ",")
}

fn mayuscula(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
