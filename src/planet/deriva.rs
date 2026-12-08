//! Deriva continental del planeta «Tierra».
//!
//! Los continentes son bloques rígidos con su contorno actual, simplificado a mano
//! (`deriva.json`). En cada fecha clave cada bloque tiene una posición (centro y giro); entre
//! fechas se interpola la rotación (slerp). Para cada casilla se busca qué bloques la cubren
//! deshaciendo la rotación de cada bloque y mirando si el punto cae dentro de su contorno actual.
//! Las casillas que cubren dos bloques a la vez son cordilleras de choque.
//!
//! La misma lógica está en `build-tools/deriva/deriva.py`, que pinta los mapas de prueba.

use std::sync::LazyLock;

use serde::Deserialize;

use super::*;

/// Id del planeta inicial que tiene deriva continental.
pub const PLANETA_TIERRA: &str = "tierra";
/// Cada cuántos ciclos se mueven los continentes (20 ciclos = 1 millón de años).
pub const CICLOS_DERIVA: u64 = 20;

/// Alturas del modelo [m]: fondo oceánico, continente, variación del relieve y cordillera.
const ALTURA_OCEANO: f32 = 1500.0;
const VARIACION_FONDO: f32 = 400.0;
const ALTURA_CONTINENTE: f32 = 4600.0;
const VARIACION_RELIEVE: f32 = 700.0;
const ALTURA_CORDILLERA: f32 = 1800.0;

#[derive(Deserialize)]
struct Datos {
    bloques: Vec<BloqueDatos>,
    #[serde(default)]
    grupos: Vec<GrupoDatos>,
}

#[derive(Deserialize)]
struct BloqueDatos {
    id: String,
    /// Contornos actuales, en (lon, lat) grados
    contornos: Vec<Vec<(f64, f64)>>,
    claves: Vec<ClaveDatos>,
}

#[derive(Deserialize)]
struct ClaveDatos {
    ma: f64,
    lat: f64,
    lon: f64,
    #[serde(default)]
    giro: f64,
}

#[derive(Deserialize)]
struct GrupoDatos {
    miembros: Vec<String>,
    base: f64,
    claves: Vec<ClaveGrupoDatos>,
}

#[derive(Deserialize)]
struct ClaveGrupoDatos {
    ma: f64,
    polo: (f64, f64),
    angulo: f64,
}

struct Bloque {
    contornos: Vec<Vec<(f64, f64)>>,
    /// Caja (lon_min, lon_max, lat_min, lat_max) de los contornos, para descartar rápido
    caja: (f64, f64, f64, f64),
    claves: Vec<(f64, Quat)>,
    /// Rotaciones del grupo (antes de su base) y la base
    grupo: Option<(f64, Vec<(f64, Quat)>)>,
}

static BLOQUES: LazyLock<Vec<Bloque>> = LazyLock::new(|| {
    let datos: Datos =
        serde_json::from_str(include_str!("deriva.json")).expect("deriva.json no es válido");
    datos
        .bloques
        .iter()
        .map(|b| {
            let centro = centro(&b.contornos[0]);
            let mut claves = vec![(0.0, Quat::IDENTIDAD)];
            for k in &b.claves {
                let t = vec_latlon(k.lat, k.lon);
                let q = Quat::eje(t, k.giro.to_radians()).mul(Quat::mover(centro, t));
                claves.push((k.ma, q));
            }
            claves.sort_by(|a, b| a.0.total_cmp(&b.0));
            let grupo = datos
                .grupos
                .iter()
                .find(|g| g.miembros.contains(&b.id))
                .map(|g| {
                    let mut ks = vec![(g.base, Quat::IDENTIDAD)];
                    for k in &g.claves {
                        let eje = vec_latlon(k.polo.0, k.polo.1);
                        ks.push((k.ma, Quat::eje(eje, k.angulo.to_radians())));
                    }
                    ks.sort_by(|a, b| a.0.total_cmp(&b.0));
                    (g.base, ks)
                });
            let mut caja = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
            for &(lon, lat) in b.contornos.iter().flatten() {
                caja.0 = caja.0.min(lon);
                caja.1 = caja.1.max(lon);
                caja.2 = caja.2.min(lat);
                caja.3 = caja.3.max(lat);
            }
            Bloque {
                contornos: b.contornos.clone(),
                caja,
                claves,
                grupo,
            }
        })
        .collect()
});

impl Bloque {
    fn rotacion(&self, ma: f64) -> Quat {
        if let Some((base, ks)) = &self.grupo
            && ma < *base
        {
            return interpolar(ks, ma).mul(interpolar(&self.claves, *base));
        }
        interpolar(&self.claves, ma)
    }

    fn contiene(&self, lon: f64, lat: f64) -> bool {
        if lon < self.caja.0 || lon > self.caja.1 || lat < self.caja.2 || lat > self.caja.3 {
            return false;
        }
        self.contornos.iter().any(|c| dentro(lon, lat, c))
    }
}

/// Qué hay en una casilla: cuántos bloques la cubren y su posición actual en el primero.
#[derive(Clone, Copy, Default)]
pub struct Cobertura {
    pub n: u8,
    /// Posición actual del punto en el primer bloque que lo cubre, o la de la casilla si es mar
    lon0: f64,
    lat0: f64,
}

/// Cobertura de cada casilla del mapa en la fecha `ma`.
pub fn coberturas(ma: f64, w: u32, h: u32) -> Array2d<Cobertura> {
    let inversas: Vec<Quat> = BLOQUES.iter().map(|b| b.rotacion(ma).conj()).collect();
    Array2d::from_fn(w, h, |(x, y)| {
        // Misma proyección que el juego (Planet::calc_longitude_latitude): la fila 0 es el sur
        // y las filas tienen la misma área (latitud = asin).
        let lat = ((2.0 * y as f64 + 1.0) / h as f64 - 1.0)
            .clamp(-1.0, 1.0)
            .asin()
            .to_degrees();
        let lon = -180.0 + (x as f64 + 0.5) * 360.0 / w as f64;
        let v = vec_latlon(lat, lon);
        let mut c = Cobertura {
            n: 0,
            lon0: lon,
            lat0: lat,
        };
        for (b, qi) in BLOQUES.iter().zip(&inversas) {
            let (lat0, lon0) = latlon(qi.rotar(v));
            if b.contiene(lon0, lat0) {
                if c.n == 0 {
                    c.lon0 = lon0;
                    c.lat0 = lat0;
                }
                c.n = c.n.saturating_add(1);
            }
        }
        c
    })
}

/// Altura que da el modelo a una casilla.
pub fn altura(c: &Cobertura) -> f32 {
    match c.n {
        // El fondo del océano no es plano: si lo fuera, el nivel del mar se quedaría pegado a él
        // y los océanos se secarían con muy poca agua evaporada.
        0 => ALTURA_OCEANO + VARIACION_FONDO * relieve(c.lon0 * 1.7, c.lat0 * 1.3),
        n => {
            ALTURA_CONTINENTE
                + VARIACION_RELIEVE * relieve(c.lon0, c.lat0)
                + ALTURA_CORDILLERA * (n - 1).min(2) as f32
        }
    }
}

/// Mapa de alturas completo en la fecha `ma` (para crear el planeta).
pub fn mapa_altura(ma: f64, w: u32, h: u32) -> Vec<f32> {
    let c = coberturas(ma, w, h);
    let mut v = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            v.push(altura(&c[(x, y)]));
        }
    }
    v
}

/// Mueve los continentes del planeta «Tierra» cada millón de años. Suma a cada casilla lo que
/// cambia la altura del modelo, así que se conservan los cambios hechos por volcanes o por el
/// jugador.
pub fn advance(planet: &mut Planet, sim: &mut Sim, params: &Params) {
    if planet.basics.origin != PLANETA_TIERRA
        || planet.cycles == 0
        || planet.cycles % CICLOS_DERIVA != 0
    {
        return;
    }
    let ahora = super::geologia::ma(planet.cycles);
    let antes = super::geologia::ma(planet.cycles - CICLOS_DERIVA);
    let (w, h) = planet.map.size();
    let c_antes = coberturas(antes, w, h);
    let c_ahora = coberturas(ahora, w, h);

    let mut rifts = Vec::new();
    for p in planet.map.iter_idx() {
        let delta = altura(&c_ahora[p]) - altura(&c_antes[p]);
        if delta != 0.0 {
            planet.map[p].height = (planet.map[p].height + delta).max(0.0);
        }
        // Donde un continente se abre aparece océano nuevo con volcanes.
        if c_antes[p].n > 0 && c_ahora[p].n == 0 {
            rifts.push(p);
        }
    }
    for p in rifts {
        if sim.rng.random_bool(0.05) {
            let event =
                super::geological_event::volcanic_eruption_tile_event(planet, sim, params, false);
            planet.map[p].tile_events.insert(event);
        }
    }
}

/// Relieve fijo de cada punto del continente (en coordenadas actuales, así viaja con él), de −1 a 1.
fn relieve(lon: f64, lat: f64) -> f32 {
    let (x, y) = (lon.to_radians(), lat.to_radians());
    let r = (3.0 * x + 1.3).sin() * (4.0 * y + 0.7).cos() * 0.5
        + (7.0 * x - 2.0 * y + 0.4).sin() * 0.3
        + (11.0 * y + 5.0 * x).cos() * 0.2;
    r as f32
}

fn dentro(lon: f64, lat: f64, poly: &[(f64, f64)]) -> bool {
    let mut d = false;
    let n = poly.len();
    for i in 0..n {
        let (x1, y1) = poly[i];
        let (x2, y2) = poly[(i + 1) % n];
        if (y1 > lat) != (y2 > lat) {
            let x = x1 + (lat - y1) * (x2 - x1) / (y2 - y1);
            if lon < x {
                d = !d;
            }
        }
    }
    d
}

fn centro(contorno: &[(f64, f64)]) -> [f64; 3] {
    let mut s = [0.0; 3];
    for &(lon, lat) in contorno {
        let v = vec_latlon(lat, lon);
        for i in 0..3 {
            s[i] += v[i];
        }
    }
    normalizar(s)
}

fn interpolar(ks: &[(f64, Quat)], ma: f64) -> Quat {
    if ma <= ks[0].0 {
        return ks[0].1;
    }
    let ultimo = ks[ks.len() - 1];
    if ma >= ultimo.0 {
        return ultimo.1;
    }
    for par in ks.windows(2) {
        let ((m0, q0), (m1, q1)) = (par[0], par[1]);
        if m0 <= ma && ma <= m1 {
            return q0.slerp(q1, (ma - m0) / (m1 - m0));
        }
    }
    ultimo.1
}

fn vec_latlon(lat: f64, lon: f64) -> [f64; 3] {
    let (la, lo) = (lat.to_radians(), lon.to_radians());
    [la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()]
}

fn latlon(v: [f64; 3]) -> (f64, f64) {
    (
        v[2].clamp(-1.0, 1.0).asin().to_degrees(),
        v[1].atan2(v[0]).to_degrees(),
    )
}

fn normalizar(v: [f64; 3]) -> [f64; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / n, v[1] / n, v[2] / n]
}

fn cruz(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Cuaternión de rotación (w, x, y, z).
#[derive(Clone, Copy, Debug)]
struct Quat([f64; 4]);

impl Quat {
    const IDENTIDAD: Quat = Quat([1.0, 0.0, 0.0, 0.0]);

    fn eje(eje: [f64; 3], angulo: f64) -> Quat {
        let n = (eje[0] * eje[0] + eje[1] * eje[1] + eje[2] * eje[2]).sqrt();
        if n < 1e-12 {
            return Quat::IDENTIDAD;
        }
        let s = (angulo / 2.0).sin() / n;
        Quat([(angulo / 2.0).cos(), eje[0] * s, eje[1] * s, eje[2] * s])
    }

    /// Rotación por el círculo máximo que lleva `a` a `b`.
    fn mover(a: [f64; 3], b: [f64; 3]) -> Quat {
        let d = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
        let angulo = d.acos();
        let eje = cruz(a, b);
        if (eje[0] * eje[0] + eje[1] * eje[1] + eje[2] * eje[2]).sqrt() < 1e-9 {
            if angulo < 1.0 {
                return Quat::IDENTIDAD;
            }
            let otro = if a[2].abs() < 0.9 {
                [0.0, 0.0, 1.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            return Quat::eje(otro, std::f64::consts::PI);
        }
        Quat::eje(eje, angulo)
    }

    fn mul(self, b: Quat) -> Quat {
        let [w1, x1, y1, z1] = self.0;
        let [w2, x2, y2, z2] = b.0;
        Quat([
            w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2,
            w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
            w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
            w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
        ])
    }

    fn conj(self) -> Quat {
        let [w, x, y, z] = self.0;
        Quat([w, -x, -y, -z])
    }

    fn rotar(self, v: [f64; 3]) -> [f64; 3] {
        let r = self.mul(Quat([0.0, v[0], v[1], v[2]])).mul(self.conj());
        [r.0[1], r.0[2], r.0[3]]
    }

    fn slerp(self, b: Quat, t: f64) -> Quat {
        let a = self.0;
        let mut b = b.0;
        let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
        if d < 0.0 {
            b = [-b[0], -b[1], -b[2], -b[3]];
            d = -d;
        }
        let r = if d > 0.9995 {
            let r = [0, 1, 2, 3].map(|i| a[i] + t * (b[i] - a[i]));
            let n = r.iter().map(|x| x * x).sum::<f64>().sqrt();
            r.map(|x| x / n)
        } else {
            let th = d.acos();
            let (sa, sb) = (((1.0 - t) * th).sin(), (t * th).sin());
            [0, 1, 2, 3].map(|i| (sa * a[i] + sb * b[i]) / th.sin())
        };
        Quat(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presente_es_el_mapa_actual() {
        let c = coberturas(0.0, 128, 64);
        // Centro de África (lat ~0, lon ~20) es tierra; centro del Pacífico (0, −140) es mar.
        assert!(c[Coords::new(71, 31)].n > 0);
        assert_eq!(c[Coords::new(14, 31)].n, 0);
    }
}
