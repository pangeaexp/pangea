use bevy_egui::egui;
use geom::Coords;

use crate::planet::{
    AnimalId, Params, Planet, corredores,
    riesgo_antropoceno::{self, Factor},
};

pub(super) fn mostrar(
    ui: &mut egui::Ui,
    planet: &Planet,
    params: &Params,
    p: Coords,
    fijada: bool,
) -> Option<(AnimalId, Coords)> {
    if !riesgo_antropoceno::disponible(planet) {
        return None;
    }
    let mut abrir = None;
    ui.separator();
    egui::CollapsingHeader::new(t!("riesgo-antropoceno/titulo"))
        .id_salt("antropoceno-riesgo-fauna")
        .show(ui, |ui| {
            ui.set_max_width(super::indicators::TILE_INFO_INDICATOR_WIDTH);
            let mut hay_fauna = false;
            for a in planet.map[p].animal.iter().flatten() {
                let Some(r) = riesgo_antropoceno::diagnosticar(planet, p, a.id, params) else {
                    continue;
                };
                if hay_fauna {
                    ui.separator();
                }
                hay_fauna = true;
                ui.strong(t!("animal", a.id));
                ui.label(t!("riesgo-antropoceno/aptitud"; pct = porcentaje(r.aptitud)));
                if r.limites.is_empty() {
                    ui.label(t!("riesgo-antropoceno/sin-limites"));
                } else {
                    for factor in &r.limites {
                        let clave = match factor {
                            Factor::Calor => "calor",
                            Factor::Frio => "frio",
                            Factor::Oxigeno => "oxigeno",
                            Factor::Bioma => "bioma",
                            Factor::Biomasa => "biomasa",
                            Factor::Fertilidad => "fertilidad",
                            Factor::Asentamiento => "asentamiento",
                        };
                        ui.label(t!("riesgo-antropoceno", clave));
                    }
                }
                if let Some(c) = corredores::activo(planet, p, a.id) {
                    ui.label(
                        t!("riesgo-antropoceno/corredor-activo"; x = c.destino.0, y = c.destino.1),
                    );
                } else if let Some((q, cap)) = r.destino {
                    ui.label(
                        t!("riesgo-antropoceno/destino"; x = q.0, y = q.1, pct = porcentaje(cap)),
                    );
                    let puede = corredores::puede_abrir(planet, params, p, q, a.id);
                    if fijada
                        && ui
                        .add_enabled(
                            puede,
                            egui::Button::new(
                                t!("riesgo-antropoceno/abrir-corredor"; coste = corredores::COSTE),
                            ),
                        )
                        .on_disabled_hover_text(t!("riesgo-antropoceno/corredor-no-disponible"))
                        .clicked()
                    {
                        abrir = Some((a.id, q));
                    }
                } else if !r.limites.is_empty() {
                    ui.label(t!("riesgo-antropoceno/sin-destino"));
                }
            }
            if hay_fauna {
                ui.small(t!("riesgo-antropoceno/nota"));
            } else {
                ui.label(t!("riesgo-antropoceno/sin-fauna"));
            }
        });
    abrir
}

fn porcentaje(fraccion: f32) -> String {
    format!("{:.0}", 100.0 * fraccion.clamp(0.0, 1.0))
}
