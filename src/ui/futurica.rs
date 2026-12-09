use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use geom::Coords;

use crate::{
    GameSpeed,
    planet::{
        Params, Planet, Sim,
        futurica::{self, Ensayo},
    },
    screen::OccupiedScreenSpace,
};

#[derive(Resource, Default)]
pub(super) struct Estado(pub Option<Ensayo>);

pub(super) fn botones(
    ui: &mut egui::Ui,
    estado: &mut Estado,
    p: &Planet,
    sim: &Sim,
    params: &Params,
    origen: Coords,
    fijada: bool,
) {
    if !futurica::durante_aviso(p) || estado.0.is_some() {
        return;
    }
    ui.separator();
    ui.strong("Ensayo de Futúrica");
    if !fijada {
        ui.small("Fija una población con un clic o un toque.");
        return;
    }
    let mut encontrado = false;
    for a in p.map[origen].animal.iter().flatten() {
        if let Some(q) = futurica::destino(p, params, origen, a.id) {
            encontrado = true;
            ui.label(format!(
                "{} → refugio [{}, {}]",
                t!("animal", a.id),
                q.0,
                q.1
            ));
            if ui.button("Ensayar dos futuros").clicked() {
                estado.0 = Ensayo::nuevo(p, sim, params, origen, a.id, q);
            }
        }
    }
    if !encontrado {
        ui.small(
            "Elige una población fuera de un refugio y con un destino apto y libre dentro de otro.",
        );
    }
}

pub(super) fn ventana(
    mut egui: EguiContexts,
    mut estado: ResMut<Estado>,
    mut espacio: ResMut<OccupiedScreenSpace>,
    mut velocidad: ResMut<GameSpeed>,
    params: Res<Params>,
) {
    let Some(ensayo) = &mut estado.0 else {
        return;
    };
    *velocidad = GameSpeed::Paused;
    espacio.opening_modal = true;
    let ctx = egui.ctx_mut();
    let ancho = (ctx.screen_rect().width() - 34.0).clamp(120.0, 410.0);
    let alto = (ctx.screen_rect().height() - 40.0).clamp(70.0, 320.0);
    ensayo.paso(&params);
    let mut cerrar = false;
    let animal = t!("animal", ensayo.id);
    let resultado = ensayo.resultados();
    egui::Modal::new("ensayo-dos-futuros".into()).show(ctx, |ui| {
        ui.set_width(ancho);
        ui.set_max_width(ancho);
        ui.set_min_height(alto.min(255.0));
        egui::ScrollArea::vertical()
            .max_height(alto)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.heading("Dos futuros del mismo planeta");
                ui.label(format!("{animal} en [{}, {}]. Refugio: [{}, {}].", ensayo.origen.0, ensayo.origen.1, ensayo.destino.0, ensayo.destino.1));
                if let Some([sin, con]) = resultado {
                    let si_no = |ok| if ok { "Sí" } else { "No" };
                    ui.separator();
                    egui::Grid::new("resultados-futurica")
                        .num_columns(3).striped(true).spacing([6.0, 5.0])
                        .show(ui, |ui| {
                            ui.strong("En el refugio");
                            ui.strong("Sin actuar");
                            ui.strong("Corredor");
                            ui.end_row();
                            for (titulo, a, b) in [
                                ("Llegaron a tiempo", sin.primera_llegada.is_some(), con.primera_llegada.is_some()),
                                ("A cubierto al golpe", sin.a_cubierto, con.a_cubierto),
                                ("Presentes 5 ciclos después", sin.presente_despues, con.presente_despues),
                            ] {
                                ui.add_sized([ancho * 0.43, 0.0], egui::Label::new(titulo).wrap());
                                ui.label(si_no(a));
                                ui.label(si_no(b));
                                ui.end_row();
                            }
                        });
                    ui.label(format!("Corredor: {} de energía solo en el ensayo.", crate::planet::corredores::COSTE));
                    ui.small("Un ensayo por opción. Se mide presencia en la casilla de destino, no supervivencia individual.");
                } else {
                    ui.label("Calculando ambos futuros con el motor de Pangea…");
                    ui.add(egui::ProgressBar::new(ensayo.procesados as f32 / ensayo.total() as f32).show_percentage());
                }
                ui.small("No cambia el planeta ni guarda.");
                cerrar = ui.button(if resultado.is_some() { "Volver al mapa" } else { "Cancelar ensayo" }).clicked();
            });
    });
    if cerrar {
        estado.0 = None;
    }
}
