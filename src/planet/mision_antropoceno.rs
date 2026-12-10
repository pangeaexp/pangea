//! Escenario de jugabilidad aislado. No escribe en Planet ni en las partidas.
pub const RONDAS: usize = 4;
pub const ANOS_POR_RONDA: usize = 25;
pub const ACCIONES: u8 = 2;
pub const POBLACIONES_INICIALES: [u8; 2] = [10, 9];
pub const CAPACIDAD_VALLE: [u8; 2] = [8, 3];
const VELOCIDAD_MIGRACION: u8 = 3;
// Límites independientes: restaurar hábitat no cambia la tolerancia al calor.
const LIMITE_CALOR: [[u8; 2]; RONDAS] = [[10, 9], [8, 9], [4, 9], [0, 9]];
const LIMITE_HABITAT: [[u8; 2]; RONDAS] = [[10, 8], [10, 6], [10, 4], [10, 2]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    Refugio(usize),
    Corredor(usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cambio {
    pub migraron: [u8; 2],
    pub perdidas: [u8; 2],
}

#[derive(Clone, Debug)]
pub struct Mision {
    pub ronda: usize,
    pub acciones: u8,
    pub bosque: [u8; 2],
    pub valle: [u8; 2],
    pub refugio: [bool; 2],
    pub corredor: [bool; 2],
    pub ultimo: Cambio,
}

impl Default for Mision {
    fn default() -> Self {
        Self {
            ronda: 0,
            acciones: ACCIONES,
            bosque: POBLACIONES_INICIALES,
            valle: [0; 2],
            refugio: [false; 2],
            corredor: [false; 2],
            ultimo: Cambio::default(),
        }
    }
}

impl Mision {
    pub fn terminada(&self) -> bool {
        self.ronda == RONDAS
    }

    pub fn puede(&self, accion: Accion) -> bool {
        if self.terminada() || self.acciones == 0 {
            return false;
        }
        let (i, usada) = match accion {
            Accion::Refugio(i) => (i, &self.refugio),
            Accion::Corredor(i) => (i, &self.corredor),
        };
        i < self.bosque.len() && self.bosque[i] > 0 && !usada[i]
    }

    pub fn actuar(&mut self, accion: Accion) {
        if !self.puede(accion) {
            return;
        }
        match accion {
            Accion::Refugio(i) => self.refugio[i] = true,
            Accion::Corredor(i) => self.corredor[i] = true,
        }
        self.acciones -= 1;
    }

    pub fn capacidad_proxima(&self, i: usize) -> Option<u8> {
        let calor = LIMITE_CALOR.get(self.ronda)?[i];
        let habitat = LIMITE_HABITAT[self.ronda][i] + if self.refugio[i] { 6 } else { 0 };
        Some(calor.min(habitat))
    }

    pub fn avanzar(&mut self) {
        if self.terminada() {
            return;
        }
        let mut cambio = Cambio::default();
        for (i, capacidad_valle) in CAPACIDAD_VALLE.into_iter().enumerate() {
            let capacidad = self.capacidad_proxima(i).unwrap();
            let exceso = self.bosque[i].saturating_sub(capacidad);
            // Solo se desplazan las poblaciones desplazadas por la presión de esta ronda.
            // La restauración abre la ruta; no transporta población ni crea individuos.
            let migran = if self.corredor[i] {
                exceso
                    .min(capacidad_valle - self.valle[i])
                    .min(VELOCIDAD_MIGRACION)
            } else {
                0
            };
            self.valle[i] += migran;
            self.bosque[i] -= exceso;
            cambio.migraron[i] = migran;
            cambio.perdidas[i] = exceso - migran;
        }
        self.ultimo = cambio;
        self.ronda += 1;
    }

    /// Recuento del escenario; las poblaciones que migraron siguen vivas.
    pub fn balance_total(&self) -> (u16, u16) {
        let vivas = (0..self.bosque.len()).map(|i| u16::from(self.vivas(i))).sum();
        let iniciales = POBLACIONES_INICIALES.into_iter().map(u16::from).sum();
        (vivas, iniciales)
    }

    pub fn vivas(&self, i: usize) -> u8 {
        self.bosque[i] + self.valle[i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jugar(acciones: &[Accion]) -> Mision {
        let mut m = Mision::default();
        for &a in acciones {
            m.actuar(a);
        }
        while !m.terminada() {
            let antes = [m.vivas(0), m.vivas(1)];
            m.avanzar();
            for (i, inicial) in antes.into_iter().enumerate() {
                assert_eq!(inicial, m.vivas(i) + m.ultimo.perdidas[i]);
                assert!(m.valle[i] <= CAPACIDAD_VALLE[i]);
            }
        }
        m
    }

    #[test]
    fn elegir_segun_la_causa_salva_mas_que_dos_refugios_o_no_intervenir() {
        let nada = jugar(&[]);
        let refugios = jugar(&[Accion::Refugio(0), Accion::Refugio(1)]);
        let mixta = jugar(&[Accion::Corredor(0), Accion::Refugio(1)]);
        assert_eq!((nada.vivas(0), nada.vivas(1)), (0, 2));
        assert_eq!((refugios.vivas(0), refugios.vivas(1)), (0, 8));
        assert_eq!((mixta.vivas(0), mixta.vivas(1)), (8, 8));
        assert_eq!(mixta.bosque[0], 0);
        assert_eq!(mixta.valle[0], 8);
        assert_eq!(nada.balance_total(), (2, 19));
        assert_eq!(refugios.balance_total(), (8, 19));
        assert_eq!(mixta.balance_total(), (16, 19));
    }

    #[test]
    fn gasto_y_reinicio_no_permiten_acciones_duplicadas_o_tardias() {
        let mut m = Mision::default();
        m.actuar(Accion::Corredor(0));
        m.actuar(Accion::Corredor(0));
        m.actuar(Accion::Refugio(2));
        assert_eq!(m.acciones, 1);
        m.actuar(Accion::Refugio(1));
        assert!(!m.puede(Accion::Corredor(1)));
        assert_eq!(Mision::default().acciones, ACCIONES);
        let mut fin = jugar(&[]);
        assert!(!fin.puede(Accion::Refugio(1)));
        fin.avanzar();
        assert_eq!(fin.ronda, RONDAS);
    }

    #[test]
    fn un_corredor_tardio_no_recupera_poblaciones_ya_perdidas() {
        let mut m = Mision::default();
        for _ in 0..3 {
            m.avanzar();
        }
        m.actuar(Accion::Corredor(0));
        m.avanzar();
        assert_eq!(m.vivas(0), 3);
    }
}
