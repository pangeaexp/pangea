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
  const m = useRef({ datos: new Map(), modificadas: new Set(), ultimoTexto: null, lecturas: 0, leyendo: 0, sucio: false, temporizador: null, ultima: 0 })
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
    const texto = JSON.stringify(Object.fromEntries(st.datos))
    st.ultimoTexto = texto
    try { escribir.current(texto) } catch (e) { st.sucio = true; console.error('Pangea: no se pudo guardar', e); return }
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

  const cambiar = k => { m.current.modificadas.add(k); programar(k.startsWith('saves/')) }
  const partidas = () => new Set([...m.current.datos.keys()].filter(k => k.startsWith('saves/')).map(k => k.split('/')[1])).size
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
      try { escribirMetricas(JSON.stringify({ fecha: new Date().toISOString(), fps: muestras, agente: navigator.userAgent })) } catch {}
    }, 10000)
    return () => { vivo = false; cancelAnimationFrame(id); clearInterval(intervalo) }
  }, [activo])
  return fps
}

const caja = { position: 'relative', width: 'min(100%, calc(78vh * 16 / 9))', margin: '0 auto', aspectRatio: '16 / 9', background: '#0d0d0d', borderRadius: 8, overflow: 'hidden' }
const capa = { position: 'absolute', inset: 0, display: 'grid', placeContent: 'center', justifyItems: 'center', gap: 12, color: '#f3ead7', textAlign: 'center', padding: 16 }

export function Pangea({ glue, wasm, recursos }) {
  const sesion = useRef(null)
  const [estado, setEstado] = useState('inactivo')
  const [mensaje, setMensaje] = useState('')
  const [verFps, setVerFps] = useState(false)
  const guardado = useGuardado()
  const metricas = useStoreText(METRICAS, 'informe')
  const fps = useMedidor(estado === 'jugando', metricas.setText)

  function parar(motivo) {
    const s = sesion.current
    if (!s) return
    sesion.current = null
    s.control.estado = 2
    setTimeout(() => {
      s.audios.forEach(a => { if (a.state !== 'closed') a.close().catch(() => {}) })
      try { s.lienzo?.getContext('webgl2')?.getExtension('WEBGL_lose_context')?.loseContext() } catch {}
      if (globalThis.pangeaKunobi === s.puente) delete globalThis.pangeaKunobi
    }, 500)
    setEstado(motivo === 'salir' ? 'inactivo' : 'parado')
  }

  useEffect(() => () => parar('salir'), [])

  // Pausa cuando la página no se ve (otra ventana, otra página o fuera de la vista).
  const contenedor = useRef(null)
  useEffect(() => {
    let visible = true
    const act = () => {
      const s = sesion.current
      if (!s || s.control.estado === 2) return
      const pausa = document.hidden || !visible
      s.control.estado = pausa ? 1 : 0
      s.audios.forEach(a => { if (a.state !== 'closed') (pausa ? a.suspend() : a.resume()).catch(() => {}) })
    }
    document.addEventListener('visibilitychange', act)
    const obs = typeof IntersectionObserver === 'function' ? new IntersectionObserver(e => { visible = e[e.length - 1].isIntersecting; act() }) : null
    if (contenedor.current) obs?.observe(contenedor.current)
    return () => { document.removeEventListener('visibilitychange', act); obs?.disconnect() }
  }, [])

  async function jugar() {
    if (sesion.current) return
    setEstado('cargando'); setMensaje('')
    const control = { estado: 0 }
    const audios = new Set()
    const puente = {
      ...guardado.almacen,
      urlRecursos: () => recursos,
      estado: () => control.estado,
      salir: () => parar('salir'),
    }
    const s = { control, audios, puente, lienzo: contenedor.current?.querySelector('canvas') }
    sesion.current = s
    globalThis.pangeaKunobi = puente
    try {
      const init = await cargarGlue(glue, audios)
      const r = await fetch(wasm)
      if (!r.ok) throw new Error(`No se pudo leer el motor (HTTP ${r.status}).`)
      const bytes = await new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
      const modulo = await WebAssembly.compile(bytes)
      if (sesion.current !== s) return
      setEstado('jugando')
      await new Promise(res => requestAnimationFrame(res))
      try {
        await init({ module_or_path: modulo })
      } catch (e) {
        // winit en la web puede lanzar una excepción de control de flujo al arrancar el bucle.
        if (!String(e?.message ?? e).includes('Using exceptions for control flow')) throw e
      }
      s.lienzo?.focus({ preventScroll: true })
    } catch (e) {
      console.error('Pangea: error al iniciar', e)
      parar('error')
      setMensaje(e instanceof Error ? e.message : String(e))
      setEstado('error')
    }
  }

  return (
    <section aria-label="Pangea">
      <div ref={contenedor} style={caja}>
        <canvas id="game-screen" tabIndex={0} style={{ display: 'block', width: '100%', height: '100%', touchAction: 'none', outline: 'none' }} />
        {estado !== 'jugando' && (
          <div style={capa}>
            {estado === 'cargando' ? <p role="status">Cargando Pangea…</p> : (
              <>
                <h2 style={{ margin: 0 }}>Pangea</h2>
                {mensaje && <p role="alert">{mensaje}</p>}
                {estado === 'parado' && <p>El juego se ha detenido. Pulsa Jugar para volver a empezar desde tu última partida guardada.</p>}
                <button type="button" onClick={jugar} disabled={!guardado.listo} style={{ padding: '0.55rem 1.5rem', borderRadius: 8, background: '#e0b46b', color: '#1b140c', fontWeight: 700, cursor: 'pointer' }}>
                  {!guardado.listo ? 'Cargando partida…' : estado === 'error' ? 'Reintentar' : 'Jugar'}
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
