//! Pangea: el programa de Marte de la civilización de La Tierra, con las cifras de los estudios.
//!
//! El guardián no interviene: la civilización avanza sola, logro a logro, cuando se dan las
//! condiciones en La Tierra.
//!
//! 1. Energía limpia: más de la mitad de la energía no es fósil y el calentamiento por CO₂ ha
//!    dejado de subir.
//! 2. Industria en la Luna y en órbita: asentamientos en la edad espacial, con una población que
//!    no baja, durante 50 años seguidos.
//! 3. Base permanente en Marte: con los dos anteriores, unos 30 años de viajes (una ventana de
//!    lanzamiento cada 26 meses) hasta que la base se sostiene.
//! 4. Calentar Marte: fábricas de la base sueltan nanovarillas que retienen el calor. Con unos
//!    30 litros por segundo calientan Marte más de 30 K en pocos años; caen en una década, así
//!    que hay que reponerlas siempre (Ansari y otros, 2024). Las fábricas tardan un siglo en
//!    llegar a ese ritmo (estimación del juego). Con el calor se libera el CO₂ del
//!    casquete y del suelo, pero solo llega a unos 20 mbar (Jakosky y Edwards, 2018).
//! 5. Vida pionera: con agua líquida en verano, microbios y líquenes traídos de La Tierra
//!    sobreviven y se extienden. Es el final de la partida.
//! 6. Aire respirable (optativo): la fotosíntesis tardaría unos 100.000 años en llenar el aire de
//!    oxígeno (McKay y otros, 1991).
//!
//! Marte empieza con unos −60 °C de media y 6 mbar de presión, casi en el punto triple del agua
//! (6,1 mbar): el hielo pasa directamente a vapor.

use super::*;

/// Temperatura media de Marte hoy [°C].
pub const TEMP_INICIAL: f32 = -60.0;
/// Presión media de Marte hoy [mbar].
pub const PRESION_INICIAL: f32 = 6.0;
/// Presión a la que se puede llegar liberando el CO₂ accesible (Jakosky y Edwards, 2018) [mbar].
pub const PRESION_MAX: f32 = 20.0;
/// Punto triple del agua [mbar]: por debajo el agua no puede estar líquida.
pub const PUNTO_TRIPLE: f32 = 6.1;
/// Calentamiento que dan las nanovarillas de Ansari y otros (2024) [K].
pub const CALOR_NANO: f32 = 30.0;
/// Años de respuesta del calor a las nanovarillas: empieza en meses y duran en el aire una
/// década, así que se nota en pocos años y se pierde en pocos años si se dejan de fabricar.
const ANOS_NANO: f64 = 3.0;
/// Años en que el CO₂ del casquete y del suelo se va liberando. No hay una cifra medida: es una
/// estimación del juego (siglos).
const ANOS_PRESION: f64 = 500.0;
/// Calentamiento extra por cada mbar de CO₂ liberado [K/mbar]. Con 20 mbar sale unos 3 K más:
/// un aire tan fino retiene poco calor. Estimación del juego.
const INVERNADERO_POR_MBAR: f32 = 0.2;
/// Calentamiento a partir del cual hay agua líquida en verano en las zonas bajas y cálidas [K].
const CALOR_AGUA: f32 = 25.0;

/// Fracción mínima de energía limpia para el logro 1.
pub const LIMPIA_LOGRO: f32 = 0.5;
/// Ciclos seguidos sin que suba el calentamiento por CO₂ para darlo por estabilizado.
const CICLOS_ESTABLE: u8 = 4;
/// Asentamientos en la edad espacial para la industria en la Luna y en órbita.
const ASENTAMIENTOS_ESPACIO: u32 = 3;
/// Años que tienen que mantenerse para el logro 2.
const ANOS_ESPACIO: f32 = 50.0;
/// Años de viajes hasta que la base se sostiene.
const ANOS_BASE: f32 = 30.0;
/// Años de veranos con agua hasta que la vida traída de La Tierra arraiga: microbios y líquenes
/// escogidos y adaptados, y tiempo para ver que sobreviven a los inviernos. Estimación del juego.
const ANOS_VIDA_ARRAIGA: f32 = 50.0;
/// Años que tardan las fábricas de la base en llegar a los 30 litros por segundo de nanovarillas.
/// Estimación del juego: Ansari y otros calculan el material, no el tiempo de construir la
/// industria en Marte.
const ANOS_FABRICAS: f32 = 100.0;
/// Años en que las fábricas de la base se paran del todo sin programa (sin repuestos ni
/// tripulación). Estimación del juego.
const ANOS_DETERIORO: f32 = 50.0;
/// Años que promedia la población para el logro 2: una plaga o un mal año no reinician la cuenta.
const ANOS_MEDIA_POB: f64 = 20.0;
/// Bajada de la población respecto a su media con la que se reinicia la cuenta del logro 2.
const BAJADA_POB: f32 = 0.03;
/// Crecimiento de la vida pionera por año, con agua líquida.
const CRECE_VIDA: f64 = 0.05;
/// Retroceso de la vida por año sin agua líquida.
const MENGUA_VIDA: f64 = 0.01;
/// Años de fotosíntesis para un aire respirable (McKay y otros, 1991).
pub const ANOS_OXIGENO: f64 = 100_000.0;

/// Número de logros del programa.
pub const LOGROS: u8 = 6;
/// Logro con el que se gana la partida (vida pionera).
pub const LOGRO_FINAL: u8 = 5;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Marte {
    /// Logros cumplidos: el bit i es el logro i + 1.
    pub logros: u8,
    /// Ciclo en que se cumplió cada logro.
    pub fechas: [u64; 6],
    /// Ciclos seguidos sin que suba el calentamiento por CO₂ en La Tierra.
    pub ciclos_estable: u8,
    /// Calentamiento por CO₂ del ciclo anterior [°C].
    pub calor_anterior: f32,
    /// Años seguidos con industria espacial.
    pub anos_espacio: f32,
    /// Años de viajes a Marte.
    pub anos_base: f32,
    /// Calentamiento de Marte por las nanovarillas [K].
    pub calor: f32,
    /// Presión media [mbar].
    pub presion: f32,
    /// Años de veranos con agua líquida desde que hay base.
    pub anos_agua: f32,
    /// Parte de los lugares habitables que ocupa la vida pionera (0 a 1).
    pub vida: f32,
    /// Años con vida pionera haciendo fotosíntesis.
    pub anos_vida: f64,
    /// Producción de nanovarillas de la base, de 0 a 1 (1 = 30 litros por segundo).
    /// `SIN_PRODUCCION` en las partidas de la fase 6, que no guardaban el campo (ver `migrar`).
    #[serde(default = "sin_produccion")]
    pub produccion: f32,
    /// Población humana media de los últimos años (unos 20), para saber si le sobra gente.
    /// (Se llamaba así cuando guardaba solo la del ciclo anterior; el nombre sigue por el guardado.)
    pub pob_anterior: f32,
}

impl Default for Marte {
    fn default() -> Self {
        Self {
            logros: 0,
            fechas: [0; 6],
            ciclos_estable: 0,
            calor_anterior: 0.0,
            anos_espacio: 0.0,
            anos_base: 0.0,
            calor: 0.0,
            presion: PRESION_INICIAL,
            anos_agua: 0.0,
            vida: 0.0,
            anos_vida: 0.0,
            produccion: 0.0,
            pob_anterior: 0.0,
        }
    }
}

impl Marte {
    /// ¿Se ha cumplido el logro n (de 1 a 6)?
    pub fn tiene(&self, n: u8) -> bool {
        (1..=LOGROS).contains(&n) && self.logros & (1 << (n - 1)) != 0
    }

    /// Temperatura media [°C].
    pub fn temperatura(&self) -> f32 {
        TEMP_INICIAL + self.calor + (self.presion - PRESION_INICIAL).max(0.0) * INVERNADERO_POR_MBAR
    }

    /// ¿Hay agua líquida en verano?
    pub fn agua_liquida(&self) -> bool {
        self.calor + (self.presion - PRESION_INICIAL).max(0.0) * INVERNADERO_POR_MBAR >= CALOR_AGUA
            && self.presion > PUNTO_TRIPLE
    }

    /// Producción actual de nanovarillas [L/s]. Una base ya lograda
    /// no fabrica si se perdió la edad espacial.
    pub fn nanovarillas_actuales(&self, espaciales: u32) -> Option<f32> {
        (self.tiene(3) && espaciales > 0).then_some(30.0 * self.produccion)
    }

    /// Progreso del aire respirable (0 a 1).
    pub fn progreso_oxigeno(&self) -> f32 {
        (self.anos_vida / ANOS_OXIGENO).min(1.0) as f32
    }

    /// Siguiente logro por cumplir, si queda alguno.
    pub fn siguiente(&self) -> Option<u8> {
        (1..=LOGROS).find(|&n| !self.tiene(n))
    }
}

/// Valor de `produccion` en una partida guardada sin el campo (fase 6). Una partida de ahora
/// puede guardar 0 con calor en Marte (fábricas paradas), así que el 0 no sirve de marca.
pub const SIN_PRODUCCION: f32 = -1.0;

fn sin_produccion() -> f32 {
    SIN_PRODUCCION
}

/// Partidas de la fase 6, guardadas sin `produccion`: las fábricas ya daban el calor que tiene
/// Marte. Se llama al cargar una partida, y en `advance` por si acaso.
pub fn migrar(m: &mut Marte) {
    if m.produccion < 0.0 {
        m.produccion = if m.tiene(3) {
            (m.calor / CALOR_NANO).clamp(0.0, 1.0)
        } else {
            0.0
        };
    }
}

/// Asentamientos de la civilización en la edad espacial.
pub fn asentamientos_espaciales(planet: &Planet) -> u32 {
    planet
        .civs
        .values()
        .map(|c| c.total_settlement[CivilizationAge::EarlySpace as usize])
        .sum()
}

pub fn advance(planet: &mut Planet, sim: &mut Sim) {
    if !guardian::activo(planet) || sim.preparando {
        return;
    }
    let anos = geologia::anos_por_ciclo(planet.cycles);
    let cycles = planet.cycles;
    let espaciales = asentamientos_espaciales(planet);
    let pob: f32 = planet.civs.values().map(|c| c.total_pop).sum();
    let limpia = planet.carbono_humano.limpia;
    let calor_co2 = planet.carbono_humano.calentamiento_co2();
    let mut nuevos = Vec::new();
    let m = &mut planet.marte;
    migrar(m);

    // 1. Energía limpia y clima estabilizado
    if calor_co2 <= m.calor_anterior + 0.001 {
        m.ciclos_estable = m.ciclos_estable.saturating_add(1);
    } else {
        m.ciclos_estable = 0;
    }
    m.calor_anterior = calor_co2;
    if !m.tiene(1) && limpia >= LIMPIA_LOGRO && m.ciclos_estable >= CICLOS_ESTABLE {
        nuevos.push(1);
    }

    // 2. Industria en la Luna y en órbita: le sobra gente si la población no baja. Se compara con
    // la media de unos 20 años, para que un bache de un ciclo no reinicie la cuenta.
    let media = if m.pob_anterior > 0.0 {
        m.pob_anterior
    } else {
        pob
    };
    let sobra_gente = pob >= media * (1.0 - BAJADA_POB);
    m.pob_anterior = media + (pob - media) * (1.0 - (-anos / ANOS_MEDIA_POB).exp()) as f32;
    if espaciales >= ASENTAMIENTOS_ESPACIO && sobra_gente {
        m.anos_espacio += anos as f32;
    } else if !m.tiene(2) {
        m.anos_espacio = 0.0;
    }
    if !m.tiene(2) && m.anos_espacio >= ANOS_ESPACIO {
        nuevos.push(2);
    }

    // La civilización tiene que seguir en la edad espacial para mantener el programa
    let programa = espaciales > 0;
    let logro_1_2 = (m.tiene(1) || nuevos.contains(&1)) && (m.tiene(2) || nuevos.contains(&2));

    // 3. Base permanente
    if !m.tiene(3) && logro_1_2 && programa {
        m.anos_base += anos as f32;
        if m.anos_base >= ANOS_BASE {
            nuevos.push(3);
        }
    }

    // 4. Calentar Marte: las fábricas de la base crecen y reponen las nanovarillas mientras
    // siga el programa
    let base = m.tiene(3) || nuevos.contains(&3);
    if base && programa {
        m.produccion = (m.produccion + anos as f32 / ANOS_FABRICAS).min(1.0);
    } else {
        // Sin programa las fábricas se paran poco a poco: al volver hay que reponerlas.
        m.produccion = (m.produccion - anos as f32 / ANOS_DETERIORO).max(0.0);
    }
    let objetivo = if base && programa {
        CALOR_NANO * m.produccion
    } else {
        0.0
    };
    m.calor += (objetivo - m.calor) * (1.0 - (-anos / ANOS_NANO).exp()) as f32;
    let presion_objetivo =
        PRESION_INICIAL + (PRESION_MAX - PRESION_INICIAL) * (m.calor / CALOR_NANO).clamp(0.0, 1.0);
    // El CO₂ liberado no vuelve a helarse deprisa: la presión solo sube con el calor
    if presion_objetivo > m.presion {
        m.presion += (presion_objetivo - m.presion) * (1.0 - (-anos / ANOS_PRESION).exp()) as f32;
    }
    if !m.tiene(4) && m.calor >= CALOR_NANO * 0.95 {
        nuevos.push(4);
    }

    // 5. Vida pionera
    let agua = m.agua_liquida();
    if agua && base {
        m.anos_agua += anos as f32;
    }
    if !m.tiene(5) && m.tiene(4) && m.anos_agua >= ANOS_VIDA_ARRAIGA {
        nuevos.push(5);
        m.vida = m.vida.max(0.01);
    }
    if m.tiene(5) || nuevos.contains(&5) {
        let v = m.vida.max(0.01) as f64;
        m.vida = if agua {
            (logistica(v, CRECE_VIDA * anos)) as f32
        } else {
            (v * (-MENGUA_VIDA * anos).exp()) as f32
        };
        if agua {
            m.anos_vida += anos * m.vida as f64;
        }
    }

    // 6. Aire respirable
    if !m.tiene(6) && m.tiene(5) && m.anos_vida >= ANOS_OXIGENO {
        nuevos.push(6);
    }

    for n in nuevos {
        m.logros |= 1 << (n - 1);
        m.fechas[n as usize - 1] = cycles;
        let content = ReportContent::EventLogroMarte { logro: n };
        planet.reports.append(cycles, content.clone());
        sim.capitulos.push(content);
    }
}

/// Crecimiento logístico exacto tras un tiempo `rt` (ritmo × años). Con exponente negativo para
/// que no se desborde con los pasos de 50.000 años del futuro.
fn logistica(v: f64, rt: f64) -> f64 {
    v / (v + (1.0 - v) * (-rt).exp())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vida_con_pasos_geologicos() {
        let v = logistica(0.01, CRECE_VIDA * 50_000.0);
        assert!(v.is_finite() && (v - 1.0).abs() < 1e-6);
        let v = logistica(0.01, CRECE_VIDA * 25.0);
        assert!(v > 0.01 && v < 0.05);
    }

    #[test]
    fn carga_marte_sin_produccion() {
        // Marte de la fase 6, sin el campo produccion
        let mut datos = rmp_serde::to_vec(&Marte::default()).unwrap();
        // Los dos últimos campos (produccion y pob_anterior, 0.0 cada uno) no estaban
        assert_eq!(datos[0], 0x90 | 13);
        datos[0] = 0x90 | 11;
        let cola = rmp_serde::to_vec(&0.0f32).unwrap();
        datos.truncate(datos.len() - 2 * cola.len());
        let mut m: Marte = rmp_serde::from_slice(&datos).unwrap();
        assert_eq!(m.produccion, SIN_PRODUCCION);
        migrar(&mut m);
        assert_eq!(m, Marte::default());
        // Una partida de ahora con las fábricas paradas guarda 0 y sigue en 0.
        let parada = Marte {
            logros: 0b111,
            calor: 5.0,
            ..Default::default()
        };
        let mut m: Marte = rmp_serde::from_slice(&rmp_serde::to_vec(&parada).unwrap()).unwrap();
        migrar(&mut m);
        assert_eq!(m.produccion, 0.0);
    }

    #[test]
    fn marte_sin_programa_no_cambia() {
        let m = Marte::default();
        assert_eq!(m.temperatura(), TEMP_INICIAL);
        assert!(!m.agua_liquida());
        assert_eq!(m.siguiente(), Some(1));
    }

    #[test]
    fn nanovarillas_solo_con_base_y_edad_espacial() {
        let mut m = Marte {
            produccion: 0.4,
            ..Default::default()
        };
        assert_eq!(m.nanovarillas_actuales(3), None);
        m.logros = 0b111;
        assert_eq!(m.nanovarillas_actuales(0), None);
        assert_eq!(m.nanovarillas_actuales(1), Some(12.0));
        m.produccion = 1.0;
        assert_eq!(m.nanovarillas_actuales(1), Some(30.0));
    }

    #[test]
    fn el_programa_pausa_reanuda_y_registra_la_vida_pionera() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        planet.cycles = geologia::CICLO_PRESENTE;
        planet.marte = Marte {
            logros: 0b111,
            produccion: 0.5,
            calor: 15.0,
            ..Default::default()
        };
        let humano = AnimalId::from(super::super::especies::HUMANO).unwrap();
        let edad_espacial = CivilizationAge::EarlySpace as usize;

        // Se pierde la edad espacial con una base ya construida: el panel
        // no anuncia producción y el planeta pierde calor.
        advance(&mut planet, &mut sim);
        assert!(planet.marte.calor < 15.0);
        // Sin programa, las fábricas se deterioran.
        assert!(planet.marte.produccion < 0.5);
        assert_eq!(
            planet
                .marte
                .nanovarillas_actuales(asentamientos_espaciales(&planet)),
            None
        );

        // Al recuperarla, la producción vuelve y llega la victoria.
        let mut civ = Civilization::default();
        civ.total_settlement[edad_espacial] = 3;
        planet.civs.insert(humano, civ);
        for _ in 0..20 {
            planet.cycles += 1;
            advance(&mut planet, &mut sim);
        }
        assert!(planet.marte.agua_liquida());
        assert!(planet.marte.tiene(LOGRO_FINAL));
        assert_eq!(
            planet
                .marte
                .nanovarillas_actuales(asentamientos_espaciales(&planet)),
            Some(30.0)
        );
        assert_eq!(
            planet
                .reports
                .iter()
                .filter(|r| matches!(&r.content,
                    ReportContent::EventLogroMarte { logro } if *logro == LOGRO_FINAL
                ))
                .count(),
            1
        );
    }

    #[test]
    fn migra_la_produccion_de_la_fase_6() {
        let mut m = Marte {
            logros: 0b111,
            calor: CALOR_NANO / 2.0,
            produccion: SIN_PRODUCCION,
            ..Default::default()
        };
        migrar(&mut m);
        assert_eq!(m.produccion, 0.5);
        // Sin base no hay fábricas.
        let mut m = Marte {
            calor: 1.0,
            produccion: SIN_PRODUCCION,
            ..Default::default()
        };
        migrar(&mut m);
        assert_eq!(m.produccion, 0.0);
    }

    /// Un bache pequeño de población no reinicia la cuenta del logro 2; una caída sí.
    #[test]
    fn logro_2_con_la_poblacion_media() {
        let params = crate::assets::params_de_prueba();
        let start = start_planet_to_start_params(deriva::PLANETA_TIERRA, &params);
        let mut planet = Planet::new(&start, &params);
        let mut sim = Sim::new(&planet, &params);
        // En el siglo final, con ciclos de 5 años: el logro pide 50
        planet.cycles = geologia::CICLO_PRESENTE - 20;
        let humano = AnimalId::from(super::super::especies::HUMANO).unwrap();
        let mut civ = Civilization::default();
        civ.total_settlement[CivilizationAge::EarlySpace as usize] = 3;
        civ.total_pop = 1000.0;
        planet.civs.insert(humano, civ);
        let mut paso = |planet: &mut Planet, pob: f32| {
            planet.civs.get_mut(&humano).unwrap().total_pop = pob;
            planet.cycles += 1;
            advance(planet, &mut sim);
            planet.marte.anos_espacio
        };
        assert!(paso(&mut planet, 1000.0) > 0.0);
        let antes = paso(&mut planet, 1000.0);
        // Un 2 % menos en un ciclo: la cuenta sigue
        assert!(paso(&mut planet, 980.0) > antes);
        // Un 10 % menos: se reinicia
        assert_eq!(paso(&mut planet, 900.0), 0.0);
        assert!(!planet.marte.tiene(2));
    }

    #[test]
    fn nanovarillas_dan_agua_en_verano() {
        let mut m = Marte {
            calor: CALOR_NANO,
            presion: 10.0,
            ..Default::default()
        };
        assert!(m.agua_liquida());
        assert!(m.temperatura() > -31.0 && m.temperatura() < -25.0);
        m.presion = 6.0;
        assert!(!m.agua_liquida(), "sin presión el hielo se evapora");
    }
}
