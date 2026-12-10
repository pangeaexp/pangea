use crate::planet::mision_antropoceno::{
    ACCIONES, ANOS_POR_RONDA, Accion, Mision, POBLACIONES_INICIALES, RONDAS,
};
use bevy_egui::egui;

#[derive(Clone, Debug, Default)]
pub(super) struct Pantalla {
    mision: Mision,
    zona: usize,
}

const ZONAS: [&str; 2] = ["oeste", "este"];

/// Devuelve true al volver al menú.
pub(super) fn mostrar(ctx: &egui::Context, pantalla: &mut Pantalla) -> bool {
    let m = &mut pantalla.mision;
    let mut volver = false;
    let mut reiniciar = false;
    egui::CentralPanel::default().show(ctx, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.set_max_width(660.0);
            ui.horizontal_wrapped(|ui| {
                volver = ui.button(t!("mision-antropoceno/volver")).clicked();
                reiniciar = ui.button(t!("mision-antropoceno/reiniciar")).clicked();
            });
            ui.heading(t!("mision-antropoceno/titulo"));
            ui.label(t!("mision-antropoceno/intro"; acciones = ACCIONES));
            ui.strong(t!("mision-antropoceno/estado";
                ano = m.ronda * ANOS_POR_RONDA, acciones = m.acciones));
            ui.separator();

            for (i, zona) in ZONAS.iter().enumerate() {
                ui.group(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .selectable_label(pantalla.zona == i, t!("mision-antropoceno", *zona))
                            .clicked()
                        {
                            pantalla.zona = i;
                        }
                        ui.label(t!("mision-antropoceno/bosque"; n = m.bosque[i]));
                        ui.label(if m.corredor[i] {
                            t!("mision-antropoceno/conectado")
                        } else {
                            t!("mision-antropoceno/cortado")
                        });
                        ui.label(t!("mision-antropoceno/valle"; n = m.valle[i]));
                    });
                });
            }

            ui.separator();
            if m.terminada() {
                ui.heading(t!("mision-antropoceno/balance"));
                let (vivas, iniciales) = m.balance_total();
                ui.strong(
                    t!("mision-antropoceno/balance-total"; vivas = vivas, iniciales = iniciales),
                );
                for (i, zona) in ZONAS.iter().enumerate() {
                    ui.label(t!("mision-antropoceno/resultado";
                        zona = t!("mision-antropoceno", *zona),
                        bosque = m.bosque[i], valle = m.valle[i],
                        perdidas = POBLACIONES_INICIALES[i] - m.vivas(i)));
                    if m.vivas(i) == 0 {
                        ui.strong(t!("mision-antropoceno/sin-restos";
                            zona = t!("mision-antropoceno", *zona)));
                    }
                }
            } else {
                let i = pantalla.zona;
                ui.strong(t!("mision-antropoceno", ZONAS[i]));
                ui.label(if i == 0 {
                    t!("mision-antropoceno/riesgo-oeste")
                } else {
                    t!("mision-antropoceno/riesgo-este")
                });
                ui.label(t!("mision-antropoceno/capacidad";
                    n = m.capacidad_proxima(i).unwrap()));
                ui.horizontal_wrapped(|ui| {
                    let refugio = Accion::Refugio(i);
                    let corredor = Accion::Corredor(i);
                    let a = ui.add_enabled(
                        m.puede(refugio),
                        egui::Button::new(if m.refugio[i] {
                            t!("mision-antropoceno/reforzado")
                        } else {
                            t!("mision-antropoceno/reforzar")
                        }),
                    );
                    let b = ui.add_enabled(
                        m.puede(corredor),
                        egui::Button::new(if m.corredor[i] {
                            t!("mision-antropoceno/corredor-abierto")
                        } else {
                            t!("mision-antropoceno/abrir")
                        }),
                    );
                    if a.clicked() {
                        m.actuar(refugio);
                    } else if b.clicked() {
                        m.actuar(corredor);
                    }
                });
                if m.ronda > 0 {
                    ui.label(t!("mision-antropoceno/ultimo";
                        migraron = m.ultimo.migraron[i], perdidas = m.ultimo.perdidas[i]));
                }
                ui.add_space(6.0);
                if ui
                    .button(t!("mision-antropoceno/avanzar"; anos = ANOS_POR_RONDA))
                    .clicked()
                {
                    m.avanzar();
                }
            }
            ui.add_space(8.0);
            ui.small(t!("mision-antropoceno/nota"; anos = RONDAS * ANOS_POR_RONDA));
        });
    });
    if reiniciar {
        *pantalla = Pantalla::default();
    }
    volver
}
