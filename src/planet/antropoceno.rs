//! Pangea: la civilización industrial de La Tierra y su clima, con las cifras reales.
//!
//! - Emisiones: el carbono fósil que quema la civilización sale de las casillas con carbono
//!   enterrado y va al aire como CO₂, a un ritmo por año comparable al real (unas 10 Gt de carbono
//!   al año a principios del siglo XXI, Global Carbon Budget).
//! - Sumideros: el océano y la tierra retiran ese CO₂ con la respuesta media de los modelos del
//!   ciclo del carbono de Joos y otros (2013): una parte en unos años, otra en décadas, otra en
//!   siglos y el resto en decenas de miles de años (Archer y otros, 2009).
//! - Calentamiento: el CO₂ añadido calienta con la sensibilidad climática de consenso (unos 3 °C
//!   por cada duplicación, IPCC AR6), con una parte rápida y otra lenta por la inercia del océano.
//! - Daño: por encima de 1,5 °C sobre la temperatura preindustrial los asentamientos pueden
//!   mantener menos población.
//! - Transición: la civilización instala energía limpia sola. Empieza al llegar a la edad
//!   atómica, despacio (la energía baja en carbono pasó del 6 % al 18 % en unos 50 años) y se
//!   acelera cuando el calentamiento aprieta, hasta el ritmo de las transiciones energéticas más
//!   rápidas de la historia.
//!
//! El guardián no toca nada de esto: solo puede reforzar los sumideros naturales.

use super::misc::linear_interpolation;
use super::*;

/// Gt de carbono que hacen 1 ppm de CO₂ en el aire (Global Carbon Budget).
const GTC_POR_PPM: f64 = 2.124;
/// Gt de carbono al año por unidad de energía fósil que consume la civilización del juego. Con
/// él, la civilización de una partida sin perturbaciones emite unas 10 GtC al año en el presente.
pub const GTC_POR_ENERGIA: f64 = 4.0e-5;

/// Respuesta del CO₂ a un pulso de emisión (Joos y otros, 2013, media de modelos): fracción que
/// va a cada reservorio y años de vida de cada uno. El primero, que Joos deja fijo a 1.000 años
/// vista, lo retiran el carbonato del fondo del mar y la meteorización en decenas de miles de
/// años (Archer y otros, 2009).
const FRACCIONES: [f64; 4] = [0.2173, 0.2240, 0.2824, 0.2763];
const VIDAS_ANOS: [f64; 4] = [100_000.0, 394.4, 36.54, 4.304];

/// Sensibilidad climática de equilibrio [°C por duplicación del CO₂] (IPCC AR6: unos 3 °C). El
/// clima del juego tarda miles de ciclos en responder a un cambio del efecto invernadero, sean
/// los ciclos de 25 años o de 50.000, así que este calentamiento se calcula aparte, con los
/// tiempos reales, y se suma a la temperatura del aire.
const SENSIBILIDAD: f64 = 3.0;
/// Respuesta del clima en dos cajas (Geoffroy y otros, 2013): fracción rápida y vidas en años.
const FRACCION_RAPIDA: f64 = 0.6;
const VIDAS_CLIMA_ANOS: [f64; 2] = [4.0, 250.0];

/// Capacidad de los asentamientos según el calentamiento sobre el preindustrial [°C].
const DANO_POR_CALOR: [(f32, f32); 5] =
    [(1.5, 1.0), (2.0, 0.95), (3.0, 0.8), (4.0, 0.6), (6.0, 0.3)];
/// Avisos de calentamiento [°C].
pub const UMBRALES: [f32; 4] = [1.5, 2.0, 3.0, 4.0];

/// Energía limpia: fracción inicial al llegar a la edad atómica, crecimiento por año sin
/// presión del clima y crecimiento máximo por año cuando el calentamiento pasa de
/// `PRESION_TOTAL` °C.
const LIMPIA_INICIAL: f32 = 0.05;
const LIMPIA_POR_ANO: f32 = 0.0025;
const LIMPIA_POR_ANO_MAX: f32 = 0.02;
const PRESION_DESDE: f32 = 1.0;
/// Peso máximo [%] de la hidráulica y geotérmica desde la industria.
const HIDRAULICA_MAX: u8 = 12;
const PRESION_TOTAL: f32 = 2.0;

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct CarbonoHumano {
    /// CO₂ de origen humano que sigue en el aire, por reservorio [masa del juego].
    pub reservorios: [f32; 4],
    /// Calentamiento por el CO₂ añadido que ya se nota: parte rápida y lenta [°C].
    pub calor: [f32; 2],
    /// Carbono fósil quemado en total [GtC].
    pub emitido: f64,
    /// Emisión del último ciclo [GtC al año].
    pub emision_anual: f32,
    /// Temperatura media antes de la quema de fósiles [K].
    pub temp_preindustrial: Option<f32>,
    /// Fracción de la demanda que puede cubrir la energía limpia instalada.
    pub limpia: f32,
    /// Cuántos umbrales de `UMBRALES` se han avisado.
    pub avisados: u8,
    /// Calentamiento que lleva ya la temperatura de las casillas (el que sumó el último cálculo
    /// del calor) [°C]. Al cargar una partida se resta para recuperar la temperatura sin él.
    pub aplicado: f32,
    /// CO₂ del aire tras la última cuenta de este módulo [masa del juego]; 0 si no hay cuenta.
    /// Si luego baja por otros sumideros (bosques, arrecifes, rocas), una parte de lo retirado
    /// era CO₂ humano, en proporción a lo que había.
    pub co2_contado: f32,
}

impl CarbonoHumano {
    /// CO₂ de origen humano en el aire [masa del juego].
    pub fn exceso(&self) -> f32 {
        self.reservorios.iter().sum()
    }

    /// Calentamiento del aire por el CO₂ humano [°C].
    pub fn calentamiento_co2(&self) -> f32 {
        self.calor.iter().sum()
    }
}

/// Masa de CO₂ del juego que hace 1 GtC.
fn masa_co2_por_gtc(planet: &Planet, params: &Params) -> f64 {
    let moles = planet.atmo.atm() as f64 * params.sim.mol_per_atm as f64;
    moles * 1e-6 / GTC_POR_PPM * super::atmo::MOLECULAR_WEIGHT_CO2 as f64
}

/// Calentamiento sobre la temperatura preindustrial [°C], si ya se queman fósiles.
pub fn calentamiento(planet: &Planet) -> Option<f32> {
    let t0 = planet.carbono_humano.temp_preindustrial?;
    Some(planet.stat.average_air_temp - t0)
}

/// Multiplicador de la población que pueden mantener los asentamientos con el calentamiento.
pub fn capacidad_por_calor(planet: &Planet) -> f32 {
    if !guardian::activo(planet) {
        return 1.0;
    }
    match calentamiento(planet) {
        Some(dt) => linear_interpolation(&DANO_POR_CALOR, dt),
        None => 1.0,
    }
}

fn temp_media_reciente(planet: &Planet) -> f32 {
    let t = &planet.temperaturas_recientes;
    if t.is_empty() {
        planet.stat.average_air_temp
    } else {
        t.iter().sum::<f32>() / t.len() as f32
    }
}

/// Quema el carbono fósil de las civilizaciones de La Tierra (sustituye a
/// `civ_energy::consume_buried_carbon`).
pub fn quemar_fosiles(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    let anos = geologia::anos_por_ciclo(planet.cycles);
    let mut gtc_total = 0.0;
    for (id, sum_values) in sim.civ_sum.iter() {
        let energia = sum_values.total_energy_consumption[EnergySource::FossilFuel as usize];
        // Antes de la industria el carbón apenas se usaba (forjas, algo en China): ni se gasta
        // ni cuenta en el aire.
        let industrial = planet
            .civs
            .get(&id)
            .is_some_and(|c| c.most_advanced_age >= CivilizationAge::Industrial);
        if energia <= 0.0 || !industrial {
            continue;
        }
        // El carbono enterrado de las casillas está en Mt.
        let disponible: f32 = sum_values
            .fossil_fuel_src_tiles
            .keys()
            .map(|m| m.into_inner())
            .sum();
        let quiero = (energia * GTC_POR_ENERGIA * anos * 1e3) as f32;
        let mt = quiero.min(disponible);
        if mt <= 0.0 {
            continue;
        }
        for (m, p) in &sum_values.fossil_fuel_src_tiles {
            let parte = mt * (m.into_inner() / disponible);
            planet.map[*p].buried_carbon = (planet.map[*p].buried_carbon - parte).max(0.0);
        }
        gtc_total += mt as f64 / 1e3;
    }
    planet.carbono_humano.emision_anual = (gtc_total / anos) as f32;
    if gtc_total <= 0.0 {
        return;
    }
    if planet.carbono_humano.temp_preindustrial.is_none() {
        planet.carbono_humano.temp_preindustrial = Some(temp_media_reciente(planet));
    }
    let co2 = gtc_total * masa_co2_por_gtc(planet, params);
    let c = &mut planet.carbono_humano;
    c.emitido += gtc_total;
    for (r, f) in c.reservorios.iter_mut().zip(FRACCIONES) {
        *r += (co2 * f) as f32;
    }
    if c.co2_contado > 0.0 {
        c.co2_contado += co2 as f32;
    }
    planet
        .atmo
        .release_carbon((co2 / super::atmo::CO2_CARBON_WEIGHT_RATIO as f64) as f32);
}

pub fn advance(planet: &mut Planet, params: &Params) {
    if !guardian::activo(planet) {
        return;
    }
    let anos = geologia::anos_por_ciclo(planet.cycles);

    // Lo que otros sumideros retiraron desde la última cuenta se lleva su parte de CO₂ humano
    let co2 = planet.atmo.mass(GasKind::CarbonDioxide);
    let c = &mut planet.carbono_humano;
    if c.co2_contado > 0.0 && co2 < c.co2_contado {
        let queda = co2 / c.co2_contado;
        for r in c.reservorios.iter_mut() {
            *r *= queda;
        }
    }

    // Sumideros: el océano y la tierra retiran el CO₂ añadido
    let mut retirado = 0.0;
    for (r, vida) in planet.carbono_humano.reservorios.iter_mut().zip(VIDAS_ANOS) {
        let quitar = *r * (1.0 - (-anos / vida).exp()) as f32;
        *r -= quitar;
        retirado += quitar;
    }
    if retirado > 0.0 {
        let co2 = planet.atmo.mass(GasKind::CarbonDioxide);
        planet
            .atmo
            .set_mass(GasKind::CarbonDioxide, (co2 - retirado).max(co2 * 0.1));
    }

    // Calentamiento por el CO₂ añadido, con la inercia del océano
    let co2 = planet.atmo.mass(GasKind::CarbonDioxide) as f64;
    let natural = (co2 - planet.carbono_humano.exceso() as f64).max(co2 * 0.01);
    let objetivo = if co2 > 0.0 {
        SENSIBILIDAD * (co2 / natural).log2()
    } else {
        0.0
    };
    let c = &mut planet.carbono_humano;
    for (i, vida) in VIDAS_CLIMA_ANOS.into_iter().enumerate() {
        let parte = if i == 0 {
            FRACCION_RAPIDA
        } else {
            1.0 - FRACCION_RAPIDA
        };
        let t = c.calor[i] as f64;
        c.calor[i] = (t + (objetivo * parte - t) * (1.0 - (-anos / vida).exp())) as f32;
    }

    // Avisos de calentamiento
    if let Some(dt) = calentamiento(planet) {
        let c = &mut planet.carbono_humano;
        while (c.avisados as usize) < UMBRALES.len() && dt >= UMBRALES[c.avisados as usize] {
            let grados = UMBRALES[c.avisados as usize];
            c.avisados += 1;
            planet
                .reports
                .append(planet.cycles, ReportContent::EventCalentamiento { grados });
        }
    }

    transicion(planet, anos as f32);
    planet.carbono_humano.co2_contado = if planet.carbono_humano.exceso() > 0.0 {
        planet.atmo.mass(GasKind::CarbonDioxide)
    } else {
        0.0
    };
    let _ = params;
}

/// La civilización instala energía limpia por sí sola, más deprisa cuanto más se calienta el
/// planeta. Limita la nuclear y la solar y eólica a lo instalado.
fn transicion(planet: &mut Planet, anos: f32) {
    let edad = planet
        .civs
        .values()
        .map(|c| c.most_advanced_age)
        .max()
        .unwrap_or_default();
    let atomica = edad >= CivilizationAge::Atomic;

    let dt = calentamiento(planet).unwrap_or(0.0);
    let c = &mut planet.carbono_humano;
    if atomica {
        let presion = ((dt - PRESION_DESDE) / (PRESION_TOTAL - PRESION_DESDE)).clamp(0.0, 1.0);
        let ritmo = LIMPIA_POR_ANO + (LIMPIA_POR_ANO_MAX - LIMPIA_POR_ANO) * presion;
        c.limpia = (c.limpia.max(LIMPIA_INICIAL) + ritmo * anos).min(1.0);
    }
    // Antes de la edad atómica la solar y eólica (molinos) y la nuclear (ninguna) van como en
    // gaia-maker. Después las limita lo instalado.
    let peso = if atomica {
        (c.limpia * 100.0).round() as u8
    } else {
        100
    };
    // Las presas y la geotermia dependen de la geografía: dan algo menos del 7 % de la energía
    // del mundo (unos 15 % de la electricidad). Con molinos de agua, antes de la industria, nada
    // las limita.
    let hidraulica = if edad >= CivilizationAge::Industrial {
        HIDRAULICA_MAX
    } else {
        100
    };
    // Lo que cubre la energía limpia deja de quemarse: el fósil queda para el resto.
    let fosil = if atomica {
        ((1.0 - c.limpia) * 100.0).round().max(0.0) as u8
    } else {
        100
    };
    for civ in planet.civs.values_mut() {
        civ.civ_control
            .energy_weight
            .insert(EnergySource::HydroGeothermal, hidraulica);
        civ.civ_control
            .energy_weight
            .insert(EnergySource::FossilFuel, fosil);
        for src in [EnergySource::Nuclear, EnergySource::SolarWind] {
            civ.civ_control.energy_weight.insert(src, peso);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respuesta_de_un_pulso() {
        // Lo que queda en el aire de un pulso de CO₂, comparado con Joos y otros (2013): unos
        // 60 % a los 20 años, 41 % a los 100 y 25 % a los 1.000.
        let queda = |anos: f64| -> f64 {
            FRACCIONES
                .iter()
                .zip(VIDAS_ANOS)
                .map(|(f, v)| f * (-anos / v).exp())
                .sum()
        };
        assert!((queda(20.0) - 0.60).abs() < 0.03, "{}", queda(20.0));
        assert!((queda(100.0) - 0.41).abs() < 0.03, "{}", queda(100.0));
        assert!((queda(1000.0) - 0.25).abs() < 0.03, "{}", queda(1000.0));
        // Y entre el 10 y el 25 % a los 10.000 años (Archer y otros, 2009).
        assert!(
            (0.1..0.25).contains(&queda(10_000.0)),
            "{}",
            queda(10_000.0)
        );
    }

    #[test]
    fn calentamiento_con_inercia() {
        // Con el CO₂ doblado de golpe y fijo: un 60 % del calentamiento en unas décadas y casi
        // los 3 °C de la sensibilidad de equilibrio en un milenio.
        let mut c = CarbonoHumano::default();
        let co2 = 2.0;
        c.reservorios = [1.0, 0.0, 0.0, 0.0];
        let paso = |c: &mut CarbonoHumano, anos: f64| {
            let objetivo = SENSIBILIDAD * (co2 / (co2 - c.exceso() as f64)).log2();
            for (i, vida) in VIDAS_CLIMA_ANOS.into_iter().enumerate() {
                let parte = if i == 0 {
                    FRACCION_RAPIDA
                } else {
                    1.0 - FRACCION_RAPIDA
                };
                let t = c.calor[i] as f64;
                c.calor[i] = (t + (objetivo * parte - t) * (1.0 - (-anos / vida).exp())) as f32;
            }
        };
        for _ in 0..6 {
            paso(&mut c, 5.0);
        }
        assert!(
            (1.8..2.3).contains(&c.calentamiento_co2()),
            "{}",
            c.calentamiento_co2()
        );
        for _ in 0..40 {
            paso(&mut c, 25.0);
        }
        assert!(
            (2.8..3.0).contains(&c.calentamiento_co2()),
            "{}",
            c.calentamiento_co2()
        );
    }
}
