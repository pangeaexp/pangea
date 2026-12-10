use crate::planet::{
    Params, Planet,
    mapa_guardian::{Efecto, Intervencion, PlanDemo},
};
use bevy_egui::egui;

pub(super) fn acciones(
    ui: &mut egui::Ui,
    planet: &Planet,
    params: &Params,
    plan: &mut PlanDemo,
    i: usize,
) -> bool {
    ui.strong(t!("riesgo-antropoceno/demo-habilidades"));
    ui.label(t!("riesgo-antropoceno/demo-restantes"; n = plan.restantes()));
    let (reforzar, destino) = plan.opciones(planet, params, i);
    if ui
        .add_enabled(
            reforzar,
            egui::Button::new(t!("mision-antropoceno/reforzar")),
        )
        .clicked()
    {
        plan.elegir(planet, params, i, Intervencion::Reforzar);
    }
    if ui
        .add_enabled(
            destino.is_some(),
            egui::Button::new(t!("mision-antropoceno/abrir")),
        )
        .clicked()
        && let Some(q) = destino
    {
        plan.elegir(planet, params, i, Intervencion::Corredor(q));
    }
    if let Some(efecto) = plan.efecto(i) {
        ui.strong(match efecto {
            Efecto::Reforzado => t!("riesgo-antropoceno/demo-reforzado"),
            Efecto::Desplazado(q) => t!("riesgo-antropoceno/demo-desplazado"; x=q.0,y=q.1),
            Efecto::NoAplicado => t!("riesgo-antropoceno/demo-no-aplicado"),
        });
    } else if let Some(accion) = plan.accion(i) {
        ui.label(match accion {
            Intervencion::Reforzar => t!("riesgo-antropoceno/demo-plan-refugio"),
            Intervencion::Corredor(q) => t!("riesgo-antropoceno/demo-plan-corredor"; x=q.0,y=q.1),
        });
    }
    ui.add_enabled(
        plan.evaluable(),
        egui::Button::new(t!("riesgo-antropoceno/demo-evaluar")),
    )
    .clicked()
}
