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
                    let pct = porcentaje(cap);
                    let coordenadas = t!("riesgo-antropoceno/destino"; x = q.0, y = q.1, pct = pct);
                    if let Some(rumbo) =
                        rumbo_vecino((p.0, p.1), (q.0, q.1), planet.map.size().0 as i32)
                    {
                        ui.label(t!("riesgo-antropoceno/destino-con-rumbo";
                            bioma = t!(planet.map[q].biome),
                            rumbo = t!("riesgo-antropoceno/rumbo", rumbo),
                            pct = pct))
                            .on_hover_text(coordenadas);
                    } else {
                        ui.label(coordenadas);
                    }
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

/// En el mapa, x aumenta hacia el este e y hacia el norte (fila 0: sur).
/// Solo la longitud es cíclica; los polos no son vecinos entre sí.
fn rumbo_vecino(origen: (i32, i32), destino: (i32, i32), ancho: i32) -> Option<&'static str> {
    let mut dx = destino.0 - origen.0;
    let dy = destino.1 - origen.1;
    if dx.abs() > 1 {
        dx -= dx.signum() * ancho;
    }
    Some(match (dx, dy) {
        (0, 1) => "norte",
        (1, 1) => "noreste",
        (1, 0) => "este",
        (1, -1) => "sureste",
        (0, -1) => "sur",
        (-1, -1) => "suroeste",
        (-1, 0) => "oeste",
        (-1, 1) => "noroeste",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::rumbo_vecino;

    #[test]
    fn rumbo_en_las_ocho_casillas_vecinas() {
        for (dx, dy, rumbo) in [
            (0, 1, "norte"),
            (1, 1, "noreste"),
            (1, 0, "este"),
            (1, -1, "sureste"),
            (0, -1, "sur"),
            (-1, -1, "suroeste"),
            (-1, 0, "oeste"),
            (-1, 1, "noroeste"),
        ] {
            assert_eq!(rumbo_vecino((5, 5), (5 + dx, 5 + dy), 128), Some(rumbo));
        }
    }

    #[test]
    fn el_rumbo_cruza_el_borde_del_mapa_pero_no_los_polos() {
        assert_eq!(rumbo_vecino((127, 32), (0, 32), 128), Some("este"));
        assert_eq!(rumbo_vecino((0, 32), (127, 33), 128), Some("noroeste"));
        assert_eq!(rumbo_vecino((0, 0), (0, 63), 128), None);
        assert_eq!(rumbo_vecino((5, 5), (7, 5), 128), None);
        assert_eq!(rumbo_vecino((5, 5), (5, 5), 128), None);
    }
}
