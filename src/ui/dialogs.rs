use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use super::{Dialog, OccupiedScreenSpace, WindowsOpenState};
use crate::{
    audio::SoundEffectPlayer,
    draw::UpdateDraw,
    manage_planet::ManagePlanetError,
    planet::{Params, Planet},
};

pub fn dialogs(
    mut egui_ctxs: EguiContexts,
    mut occupied_screen_space: ResMut<OccupiedScreenSpace>,
    mut wos: ResMut<WindowsOpenState>,
    mut update_draw: ResMut<UpdateDraw>,
    mut planet: ResMut<Planet>,
    params: Res<Params>,
    se_player: SoundEffectPlayer,
) {
    let Some(dialog) = wos.dialogs.last() else {
        return;
    };

    let mut close = false;

    occupied_screen_space.opening_modal = true;

    match dialog {
        Dialog::Civilize { p, id } => {
            egui::Modal::new("civilize-animal".into()).show(egui_ctxs.ctx_mut(), |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(t!("msg/civilize-animal"));
                    ui.label(t!("animal", id));
                    ui.separator();
                    if ui.button(t!("ok")).clicked() {
                        planet.civilize_animal(*p, *id, &params);
                        close = true;
                        update_draw.update();
                        se_player.play_with_priority("civilize", true);
                    }
                    if ui.button(t!("cancel")).clicked() {
                        close = true;
                        se_player.play("window-close");
                    }
                });
            });
        }
        Dialog::Capitulo(content) => {
            let (titulo, texto) = crate::text::capitulo(content);
            let ctx = egui_ctxs.ctx_mut();
            let pantalla = ctx.screen_rect();
            let ancho = (pantalla.width() - 34.0).clamp(100.0, 420.0);
            let alto_texto = (pantalla.height() - 112.0).max(64.0);
            egui::Modal::new("capitulo-geologico".into()).show(ctx, |ui| {
                ui.set_width(ancho);
                ui.vertical_centered(|ui| {
                    ui.heading(titulo);
                    if matches!(content, crate::planet::ReportContent::EventExtincionCerca { .. }) {
                        ui.label(t!(
                            "geologia/fecha-del-mundo";
                            fecha = crate::text::fecha_ma_barra(planet.cycles)
                        ));
                    } else {
                        ui.label(crate::text::fecha_geologica(planet.cycles));
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(alto_texto)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.label(texto);
                        #[cfg(feature = "futurica_lab")]
                        if matches!(content, crate::planet::ReportContent::EventExtincionCerca { id } if id.as_str() == "sexta") {
                            ui.label("En esta pausa, fija una población en el mapa y elige «Ensayar dos futuros».");
                        }
                        // Segunda Ley: señales lentas, en tono tranquilo.
                        let senales = crate::planet::senales::del_capitulo(&planet, &params);
                        if !senales.is_empty() {
                            ui.separator();
                            ui.strong(t!("futurica/senales/titulo"));
                            ui.small(t!("futurica/senales/intro"));
                            for s in &senales {
                                ui.label(format!("• {}", crate::text::texto_senal(s)));
                            }
                        }
                        // Predicción del guardián: la pregunta de este capítulo, si sigue abierta, o la
                        // respuesta que se acaba de dar.
                        let abierta = planet.predicciones.abierta.clone();
                        let ultima = planet.predicciones.pendientes.last().cloned();
                        let prediccion = abierta.clone().or_else(|| {
                            ultima.filter(|p| p.ciclo_desde == planet.cycles)
                        });
                        if let Some(p) = prediccion {
                            ui.separator();
                            ui.strong(t!("futurica/prediccion/titulo"));
                            ui.label(crate::text::pregunta_prediccion(&p));
                            if abierta.is_some() {
                                if matches!(
                                    p.pregunta,
                                    crate::planet::predicciones::Pregunta::Tendencia { .. }
                                ) {
                                    ui.small(t!("futurica/prediccion/pista"));
                                }
                                ui.horizontal(|ui| {
                                    if ui.button(t!("futurica/prediccion/si")).clicked() {
                                        planet.predicciones.responder(true);
                                        se_player.play("select-item");
                                    }
                                    if ui.button(t!("futurica/prediccion/no")).clicked() {
                                        planet.predicciones.responder(false);
                                        se_player.play("select-item");
                                    }
                                });
                            } else if let Some(r) = p.respuesta {
                                ui.label(t!(
                                    "futurica/prediccion/respondida";
                                    respuesta = crate::text::respuesta_prediccion(r)
                                ));
                            }
                            let pr = &planet.predicciones;
                            if pr.total() > 0 {
                                ui.small(t!(
                                    "futurica/prediccion/marcador";
                                    aciertos = pr.aciertos,
                                    total = pr.total()
                                ));
                            }
                        }
                    });
                ui.separator();
                ui.vertical_centered(|ui| {
                    if ui.button(t!("geologia/continuar")).clicked() {
                        close = true;
                        se_player.play("window-close");
                    }
                });
            });
        }
    }

    if close {
        wos.dialogs.pop();
    }
}

pub fn error_popup(
    mut egui_ctxs: EguiContexts,
    mut er_manage_planet_error: EventReader<ManagePlanetError>,
    mut occupied_screen_space: ResMut<OccupiedScreenSpace>,
    mut wos: ResMut<WindowsOpenState>,
) {
    if wos.error_popup.is_none()
        && let Some(e) = er_manage_planet_error.read().next()
    {
        wos.error_popup = Some(e.clone());
    }
    let Some(e) = &wos.error_popup else {
        return;
    };

    occupied_screen_space.opening_modal = true;

    let mut close = false;
    egui::Modal::new("error_popup".into()).show(egui_ctxs.ctx_mut(), |ui| {
        ui.vertical_centered(|ui| {
            ui_management_planet_error(ui, e);
            ui.separator();
            if ui.button(t!("close")).clicked() {
                close = true;
            }
        });
    });

    if close {
        wos.error_popup = None;
    }
}

pub fn ui_management_planet_error(ui: &mut egui::Ui, e: &ManagePlanetError) {
    if matches!(e, ManagePlanetError::Decode) {
        ui.label(t!("msg/loading-failed-desc-decode-error"));
    } else {
        ui.label(t!("msg/loading-failed-desc-not-found"));
    }
}
