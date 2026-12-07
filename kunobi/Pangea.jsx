import React, { useEffect, useRef, useState } from 'react'
import { useStoreStatus, useStoreText } from 'kunobi'

// Página de Pangea en Kunobi.
//
// El juego (Rust + Bevy compilado a wasm) habla con esta página a través de
// globalThis.pangeaKunobi (ver src/platform/wasm.rs):
//   leer, escribir, borrar, claves  guardado clave-valor, que aquí va al LiveStore pangea-partida
//   urlRecursos                      URL de assets.tar.gz dentro del espacio
//   estado                           0 en marcha, 1 en pausa (página oculta), 2 parar
//   salir                            el jugador pulsó Salir
//
// El código JS de wasm-bindgen llega como texto (?raw) y se ejecuta desde un blob en un
// <script type="module"> aparte, para que Kunobi no le añada vigilantes de bucle.

const PARTIDA = 'pangea-partida'
const METRICAS = 'pangea-metricas'
// Copias antiguas: gzip + base64 con el prefijo «z1:». Ahora se escribe el JSON tal cual, porque
// las partidas ya llegan comprimidas desde el juego y así la escritura es síncrona: no se pierde
// al cerrar o recargar la página.
const PREFIJO = 'z1:'
// Una partida guardada se escribe al momento; el resto de cambios (ajustes, datos globales) se
// agrupan como mucho cada ESPERA_ESCRITURA ms.
const ESPERA_ESCRITURA = 3000
// El almacén de Kunobi no acepta textos muy grandes: cada partida guardada ocupa unos 200 KB y con
// dos ya no se escribía nada (y al volver solo quedaba el primer autoguardado). Así que en el
// almacén se guarda solo la última partida escrita; las anteriores siguen en memoria mientras se juega.
const PARTIDAS_EN_ALMACEN = 1
// Una partida guardada es saves/<carpeta>/<archivo>; saves/achivements (los logros) no lo es.
const esPartida = k => /^saves\/[^/]+\/./.test(k)

// Diario del guardado (se envía con las métricas) para ver qué llega de verdad al almacén.
const diario = (globalThis.__pangeaDiario ??= [])
function anotar(ev, texto, extra) {
  let partidas = []
  try { partidas = Object.keys(JSON.parse(texto || '{}')).filter(k => /^saves\/[^/]+\/./.test(k)).map(k => k.slice(6)) } catch {}
  diario.push({ t: new Date().toISOString().slice(11, 19), ev, n: (texto || '').length, partidas, ...extra })
  if (diario.length > 40) diario.splice(0, diario.length - 40)
}

async function descomprimir(s) {
  if (typeof s !== 'string' || !s) return ''
  if (!s.startsWith(PREFIJO)) return s
  const bytes = Uint8Array.from(atob(s.slice(PREFIJO.length)), c => c.charCodeAt(0))
  return await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).text()
}

// Carga el glue de wasm-bindgen. Mientras se evalúa, AudioContext se sustituye por una
// subclase que apunta cada contexto creado, para poder pausarlo y cerrarlo después.
function cargarGlue(fuente, audios) {
  return new Promise((resolve, reject) => {
    const original = { AudioContext: window.AudioContext, webkitAudioContext: window.webkitAudioContext }
    for (const nombre of ['AudioContext', 'webkitAudioContext']) {
      const Base = original[nombre]
      if (Base) window[nombre] = class extends Base { constructor(...a) { super(...a); audios.add(this) } }
    }
    const restaurar = () => { for (const nombre in original) if (original[nombre]) window[nombre] = original[nombre] }
    const url = URL.createObjectURL(new Blob([fuente + '\nself.__pangeaInit = __wbg_init;\n'], { type: 'text/javascript' }))
    const s = document.createElement('script')
    s.type = 'module'
    s.src = url
    s.onload = () => { URL.revokeObjectURL(url); s.remove(); restaurar(); typeof self.__pangeaInit === 'function' ? resolve(self.__pangeaInit) : reject(new Error('No se pudo preparar el motor.')) }
    s.onerror = () => { URL.revokeObjectURL(url); s.remove(); restaurar(); reject(new Error('No se pudo cargar el motor.')) }
    document.head.appendChild(s)
  })
}

function useGuardado() {
  const { text, setText } = useStoreText(PARTIDA, 'copia')
  const estado = useStoreStatus(PARTIDA)
  const abierto = estado.status === 'open'
  const enAlmacen = abierto && estado.canEdit !== false
  // datos: la copia en memoria que lee el juego. modificadas: claves que el juego cambió desde la
  // última escritura en el almacén. ultimoTexto: el texto del almacén ya incorporado.
  const m = useRef({ datos: new Map(), modificadas: new Set(), ultimoTexto: null, recientes: [], lecturas: 0, leyendo: 0, sucio: false, temporizador: null, ultima: 0 })
  const escribir = useRef(setText)
  escribir.current = setText
  // El vaciado al desmontar usa el estado actual del almacén, no el del primer render.
  const enAlmacenRef = useRef(enAlmacen)
  enAlmacenRef.current = enAlmacen
  const [leido, setLeido] = useState(false)
  // Si el almacén no llega a abrir, se juega igual con la partida en memoria.
  const [sinEsperar, setSinEsperar] = useState(false)
  useEffect(() => { const t = setTimeout(() => setSinEsperar(true), 8000); return () => clearTimeout(t) }, [])

  // Cada vez que llega texto nuevo del almacén (al abrir, cuando termina de sincronizar o desde
  // otro dispositivo) se incorpora a la copia en memoria. Lo que el juego cambió y aún no se ha
  // escrito se conserva encima, así que nunca se pierde una partida por llegar tarde el texto.
  useEffect(() => {
    if (!abierto) return
    const st = m.current
    if (text === st.ultimoTexto) return
    anotar('llega', text)
    const lectura = ++st.lecturas
    let espera = null
    st.leyendo++
    descomprimir(text).finally(() => { st.leyendo-- }).then(t => {
      if (lectura !== st.lecturas) return
      let leidos = {}
      try { leidos = t ? JSON.parse(t) : {} } catch (e) { console.error('Pangea: copia ilegible', e) }
      const nuevos = new Map(Object.entries(leidos))
      for (const k of st.modificadas) {
        if (st.datos.has(k)) nuevos.set(k, st.datos.get(k))
        else nuevos.delete(k)
      }
      // Las partidas de esta sesión que no caben en el almacén siguen disponibles en memoria.
      for (const k of st.recientes) if (st.datos.has(k) && !nuevos.has(k)) nuevos.set(k, st.datos.get(k))
      st.datos = nuevos
      st.ultimoTexto = text
      // Si quedan cambios propios encima de lo leído, el almacén necesita una escritura más.
      if (st.modificadas.size) programar()
      // Un almacén vacío puede ser solo que aún no ha llegado el texto: se espera un momento.
      if (t) setLeido(true)
      else espera = setTimeout(() => setLeido(true), 1500)
    }).catch(e => { console.error('Pangea: no se pudo leer la copia', e); setLeido(true) })
    return () => { if (espera) clearTimeout(espera) }
  }, [abierto, text])

  // Escribe la copia en el almacén, de forma síncrona. `forzar` (al cerrar la página) no espera a
  // una lectura en curso: lo que el juego cambió queda escrito y lo leído se incorporará después.
  const volcar = (forzar = false) => {
    const st = m.current
    if (st.temporizador) { clearTimeout(st.temporizador); st.temporizador = null }
    if (!st.sucio || !enAlmacenRef.current) return
    // Con una lectura en curso se espera a que termine, para escribir ya la copia combinada.
    if (st.leyendo && !forzar) { st.temporizador = setTimeout(() => volcar(), 200); return }
    st.sucio = false
    st.ultima = performance.now()
    const texto = JSON.stringify(Object.fromEntries(copiaParaAlmacen(st)))
    st.ultimoTexto = texto
    try { escribir.current(texto); anotar(forzar ? 'escribe-al-cerrar' : 'escribe', texto) } catch (e) { st.sucio = true; anotar('error', texto, { error: String(e?.message ?? e) }); console.error('Pangea: no se pudo guardar', e); return }
    // Con una lectura en curso (escritura forzada) los cambios propios siguen protegidos: al
    // terminar la lectura se combinan encima y se programa otra escritura.
    if (!st.leyendo) st.modificadas.clear()
  }
  const programar = (urgente = false) => {
    const st = m.current
    st.sucio = true
    const espera = urgente ? 0 : Math.max(0, st.ultima + ESPERA_ESCRITURA - performance.now())
    if (st.temporizador) {
      if (!urgente) return
      clearTimeout(st.temporizador)
    }
    st.temporizador = setTimeout(() => volcar(), espera)
  }
  // Lo cambiado antes de que el almacén abriera se escribe en cuanto abre.
  useEffect(() => { if (enAlmacen && m.current.sucio) programar(true) }, [enAlmacen])
  // Al ocultar o cerrar la página, y al desmontar, lo pendiente se escribe sin esperar.
  useEffect(() => {
    const ya = () => volcar(true)
    const oculta = () => { if (document.hidden) ya() }
    document.addEventListener('visibilitychange', oculta)
    window.addEventListener('pagehide', ya)
    return () => { document.removeEventListener('visibilitychange', oculta); window.removeEventListener('pagehide', ya); ya() }
  }, [])

  const cambiar = k => {
    const st = m.current
    if (esPartida(k)) {
      st.recientes = st.recientes.filter(r => r !== k)
      if (st.datos.has(k)) st.recientes.push(k)
    }
    st.modificadas.add(k)
    programar(k.startsWith('saves/'))
  }
  const partidas = () => new Set([...m.current.datos.keys()].map(k => k.split('/')).filter(p => p[0] === 'saves' && p.length > 2).map(p => p[1])).size
  return {
    // Con el almacén abierto se espera a haber leído la copia; sin almacén (por ejemplo en un
    // enlace web) la partida vive solo en memoria.
    listo: abierto ? leido : (sinEsperar || (estado.status !== 'opening' && estado.status !== undefined)),
    estado: estado.status,
    enAlmacen,
    motivo: estado.reason,
    partidas,
    almacen: {
      leer: k => m.current.datos.get(k) ?? null,
      escribir: (k, v) => { m.current.datos.set(k, String(v)); cambiar(k) },
      borrar: k => { m.current.datos.delete(k); cambiar(k) },
      claves: () => [...m.current.datos.keys()],
    },
  }
}

// La copia que va al almacén: todo menos las partidas guardadas antiguas. Se conservan las
// PARTIDAS_EN_ALMACEN escritas más recientemente; si en esta sesión aún no se ha escrito ninguna,
// las que vinieron del almacén.
function copiaParaAlmacen(st) {
  const recientes = st.recientes.filter(k => st.datos.has(k)).slice(-PARTIDAS_EN_ALMACEN)
  if (!recientes.length) return st.datos
  const quedan = new Set(recientes)
  return new Map([...st.datos].filter(([k]) => !esPartida(k) || quedan.has(k)))
}

function useMedidor(activo, escribirMetricas) {
  const [fps, setFps] = useState(null)
  useEffect(() => {
    if (!activo) return
    let cuenta = 0, inicio = performance.now(), id = 0, vivo = true
    const muestras = []
    const paso = t => {
      if (!vivo) return
      cuenta++
      if (t - inicio >= 1000) {
        const f = Math.round(cuenta * 1000 / (t - inicio))
        muestras.push(f); if (muestras.length > 60) muestras.shift()
        setFps(f); cuenta = 0; inicio = t
      }
      id = requestAnimationFrame(paso)
    }
    id = requestAnimationFrame(paso)
    const intervalo = setInterval(() => {
      try { escribirMetricas(JSON.stringify({ fecha: new Date().toISOString(), fps: muestras, agente: navigator.userAgent, version: VERSION_MOTOR, guardado: diario })) } catch {}
    }, 5000)
    return () => { vivo = false; cancelAnimationFrame(id); clearInterval(intervalo) }
  }, [activo])
  return fps
}

const caja = { position: 'relative', width: 'min(100%, calc(78vh * 16 / 9))', margin: '0 auto', aspectRatio: '16 / 9', background: '#0d0d0d', borderRadius: 8, overflow: 'hidden' }
const capa = { position: 'absolute', inset: 0, display: 'grid', placeContent: 'center', justifyItems: 'center', gap: 12, color: '#f3ead7', textAlign: 'center', padding: 16 }

// Un solo motor por visor. Bevy no se puede volver a arrancar en la misma página: tras cerrar
// la app, sus manejadores de eventos siguen vivos y fallan («Unreachable code»). Así que el motor
// se crea una vez, con su propio lienzo, y se guarda en globalThis: «Salir» y salir de la página
// solo lo pausan, y «Jugar» lo retoma; al volver a la página se reutiliza el mismo lienzo.
// Cambia con cada versión del motor publicada en el espacio: un motor de una versión anterior que
// siga vivo en el visor no se reutiliza.
const VERSION_MOTOR = '2026-12-07.7'

function motorGlobal(wasm) {
  const clave = `${VERSION_MOTOR} ${wasm}`
  const previo = globalThis.__pangeaMotor
  if (previo && previo.clave !== clave) {
    pausarMotor(previo, true)
    previo.lienzo?.remove()
    globalThis.__pangeaMotor = null
  }
  return (globalThis.__pangeaMotor ??= {
    clave,
    control: { estado: 1 },
    audios: new Set(),
    lienzo: null,
    arranque: null, // promesa del arranque, o null si no ha arrancado
    almacen: null, // guardado del componente montado
    alSalir: null,
  })
}

function lienzoDelMotor(motor) {
  if (!motor.lienzo) {
    // Un lienzo de un motor anterior conserva el id; se le quita para que Bevy encuentre este.
    document.querySelectorAll('#game-screen').forEach(viejo => viejo.removeAttribute('id'))
    const c = document.createElement('canvas')
    c.id = 'game-screen'
    c.tabIndex = 0
    Object.assign(c.style, { display: 'block', width: '100%', height: '100%', touchAction: 'none', outline: 'none' })
    motor.lienzo = c
  }
  return motor.lienzo
}

function pausarMotor(motor, pausa) {
  motor.control.estado = pausa ? 1 : 0
  motor.audios.forEach(a => { if (a.state !== 'closed') (pausa ? a.suspend() : a.resume()).catch(() => {}) })
}

export function Pangea({ glue, wasm, recursos }) {
  const motor = motorGlobal(wasm)
  const [estado, setEstado] = useState(() => (motor.arranque ? 'pausa' : 'inactivo'))
  const [mensaje, setMensaje] = useState('')
  const [verFps, setVerFps] = useState(false)
  const guardado = useGuardado()
  const metricas = useStoreText(METRICAS, 'informe')
  const fps = useMedidor(estado === 'jugando', metricas.setText)
  const jugando = useRef(false)
  jugando.current = estado === 'jugando'

  // El puente que usa el juego apunta siempre al guardado del componente montado.
  motor.almacen = guardado.almacen
  if (globalThis.pangeaKunobi?.motor !== motor) {
    globalThis.pangeaKunobi = {
      motor,
      leer: k => motor.almacen?.leer(k) ?? null,
      escribir: (k, v) => motor.almacen?.escribir(k, v),
      borrar: k => motor.almacen?.borrar(k),
      claves: () => motor.almacen?.claves() ?? [],
      urlRecursos: () => motor.recursos,
      estado: () => motor.control.estado,
      salir: () => motor.alSalir?.(),
    }
  }
  motor.recursos = recursos

  // Coloca el lienzo del motor en esta página y lo retira (pausado) al salir de ella.
  const hueco = useRef(null)
  useEffect(() => {
    const lienzo = lienzoDelMotor(motor)
    hueco.current?.appendChild(lienzo)
    motor.alSalir = () => { pausarMotor(motor, true); setEstado('pausa') }
    return () => {
      motor.alSalir = null
      pausarMotor(motor, true)
      lienzo.remove()
    }
  }, [])

  // Pausa cuando la página no se ve (otra ventana o fuera de la vista).
  const contenedor = useRef(null)
  useEffect(() => {
    let visible = true
    const act = () => { if (jugando.current) pausarMotor(motor, document.hidden || !visible) }
    document.addEventListener('visibilitychange', act)
    const obs = typeof IntersectionObserver === 'function' ? new IntersectionObserver(e => { visible = e[e.length - 1].isIntersecting; act() }) : null
    if (contenedor.current) obs?.observe(contenedor.current)
    return () => { document.removeEventListener('visibilitychange', act); obs?.disconnect() }
  }, [])

  async function jugar() {
    setMensaje('')
    if (motor.arranque) {
      setEstado('cargando')
      try { await motor.arranque } catch {}
      if (!motor.arranque) return jugar()
      pausarMotor(motor, false)
      setEstado('jugando')
      motor.lienzo?.focus({ preventScroll: true })
      return
    }
    setEstado('cargando')
    motor.arranque = (async () => {
      const init = await cargarGlue(glue, motor.audios)
      const r = await fetch(wasm)
      if (!r.ok) throw new Error(`No se pudo leer el motor (HTTP ${r.status}).`)
      const bytes = await new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
      const modulo = await WebAssembly.compile(bytes)
      pausarMotor(motor, false)
      await new Promise(res => requestAnimationFrame(res))
      try {
        await init({ module_or_path: modulo })
      } catch (e) {
        // winit en la web lanza esta excepción a propósito al arrancar su bucle.
        if (!String(e?.message ?? e).includes('Using exceptions for control flow')) throw e
      }
    })()
    setEstado('jugando')
    try {
      await motor.arranque
      motor.lienzo?.focus({ preventScroll: true })
    } catch (e) {
      console.error('Pangea: error al iniciar', e)
      motor.arranque = null
      setMensaje(e instanceof Error ? e.message : String(e))
      setEstado('error')
    }
  }

  return (
    <section aria-label="Pangea">
      <div ref={contenedor} style={caja}>
        <div ref={hueco} style={{ position: 'absolute', inset: 0 }} />
        {estado !== 'jugando' && (
          <div style={{ ...capa, background: estado === 'pausa' ? 'rgba(13, 13, 13, 0.85)' : 'transparent' }}>
            {estado === 'cargando' ? <p role="status">Cargando Pangea…</p> : (
              <>
                <h2 style={{ margin: 0 }}>Pangea</h2>
                {mensaje && <p role="alert">{mensaje}</p>}
                <button type="button" onClick={jugar} disabled={!guardado.listo} style={{ padding: '0.55rem 1.5rem', borderRadius: 8, background: '#e0b46b', color: '#1b140c', fontWeight: 700, cursor: 'pointer' }}>
                  {!guardado.listo ? 'Cargando partida…' : estado === 'error' ? 'Reintentar' : estado === 'pausa' ? 'Continuar' : 'Jugar'}
                </button>
              </>
            )}
          </div>
        )}
      </div>
      <p style={{ fontSize: 13, textAlign: 'center' }}>
        {guardado.enAlmacen ? `La partida se guarda en este espacio${guardado.listo ? ` (partidas guardadas: ${guardado.partidas()})` : ''}.` : `En este visor la partida no se guarda al cerrar (${guardado.motivo || guardado.estado}).`}
        {' '}
        <button type="button" onClick={() => setVerFps(v => !v)} style={{ fontSize: 12, background: 'none', border: 'none', textDecoration: 'underline', cursor: 'pointer', color: 'inherit' }}>
          {verFps ? 'Ocultar fps' : 'Ver fps'}
        </button>
        {verFps && <span style={{ fontFamily: 'monospace' }}> {fps ?? '—'} fps</span>}
      </p>
    </section>
  )
}
