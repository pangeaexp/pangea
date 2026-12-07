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
const PREFIJO = 'z1:'
const ESPERA_ESCRITURA = 10000

async function comprimir(texto) {
  const datos = new Blob([texto]).stream().pipeThrough(new CompressionStream('gzip'))
  const bytes = new Uint8Array(await new Response(datos).arrayBuffer())
  let bin = ''
  for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000))
  return PREFIJO + btoa(bin)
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
  const m = useRef({ datos: null, sucio: false, temporizador: null, ultima: 0 })
  const escribir = useRef(setText)
  escribir.current = setText
  // El vaciado al desmontar usa el estado actual del almacén, no el del primer render.
  const enAlmacenRef = useRef(enAlmacen)
  enAlmacenRef.current = enAlmacen
  const [listo, setListo] = useState(false)
  // Si el almacén tarda, se juega igual con la partida en memoria.
  const [sinEsperar, setSinEsperar] = useState(false)
  useEffect(() => { const t = setTimeout(() => setSinEsperar(true), 4000); return () => clearTimeout(t) }, [])

  useEffect(() => {
    if (!abierto || m.current.datos) return
    let vivo = true
    descomprimir(text).then(t => {
      if (!vivo || m.current.datos) return
      try { m.current.datos = new Map(Object.entries(t ? JSON.parse(t) : {})) } catch { m.current.datos = new Map() }
      setListo(true)
    })
    return () => { vivo = false }
  }, [abierto, text])

  const volcar = async () => {
    const st = m.current
    st.temporizador = null
    if (!st.sucio || !st.datos || !enAlmacenRef.current) return
    st.sucio = false
    st.ultima = performance.now()
    escribir.current(await comprimir(JSON.stringify(Object.fromEntries(st.datos))))
  }
  const programar = () => {
    const st = m.current
    st.sucio = true
    if (st.temporizador) return
    st.temporizador = setTimeout(() => { volcar().catch(() => {}) }, Math.max(0, st.ultima + ESPERA_ESCRITURA - performance.now()))
  }
  // Lo cambiado antes de que el almacén abriera se escribe en cuanto abre.
  useEffect(() => { if (enAlmacen && m.current.sucio) programar() }, [enAlmacen])
  useEffect(() => () => { const st = m.current; if (st.temporizador) clearTimeout(st.temporizador); if (st.sucio) volcar().catch(() => {}) }, [])

  // Sin LiveStore (por ejemplo en un enlace web) la partida vive solo en memoria.
  const datos = () => (m.current.datos ??= new Map())
  return {
    listo: listo || sinEsperar || (estado.status !== 'opening' && !abierto),
    estado: estado.status,
    enAlmacen,
    motivo: estado.reason,
    almacen: {
      leer: k => datos().get(k) ?? null,
      escribir: (k, v) => { datos().set(k, String(v)); programar() },
      borrar: k => { datos().delete(k); programar() },
      claves: () => [...datos().keys()],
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
        {guardado.enAlmacen ? 'La partida se guarda en este espacio.' : `En este visor la partida no se guarda al cerrar (${guardado.motivo || guardado.estado}).`}
        {' '}
        <button type="button" onClick={() => setVerFps(v => !v)} style={{ fontSize: 12, background: 'none', border: 'none', textDecoration: 'underline', cursor: 'pointer', color: 'inherit' }}>
          {verFps ? 'Ocultar fps' : 'Ver fps'}
        </button>
        {verFps && <span style={{ fontFamily: 'monospace' }}> {fps ?? '—'} fps</span>}
      </p>
    </section>
  )
}
