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
// Un campo de texto de un almacén de Kunobi admite como mucho 256 KiB, y una partida guardada
// ocupa entre 210 y 240 KB (crece con las estructuras). Así que la página usa un almacén principal
// (ajustes, datos globales, logros) y tres huecos de partida; cada partida se parte en dos trozos:
// el primero va al almacén del hueco (pangea-partida-2..4) y el segundo a su pareja
// (pangea-partida-5..7). Caben las tres partidas escritas más recientemente; las anteriores
// siguen en memoria mientras se juega.
const ALMACENES = [PARTIDA, 'pangea-partida-2', 'pangea-partida-3', 'pangea-partida-4', 'pangea-partida-5', 'pangea-partida-6', 'pangea-partida-7']
const HUECOS = 3
// Lo más que cabe en el campo de texto de un almacén (256 KiB), con un poco de margen.
const LIMITE_CAMPO = 255 * 1024
const bytes = t => new TextEncoder().encode(t).length

// Cada trozo lleva delante una marca de la partida entera («marca|»): si los dos trozos no son de
// la misma escritura, la partida no se carga. Una partida sin marca es de antes de partirlas.
function marca(v) {
  let h = 2166136261
  for (let i = 0; i < v.length; i += 61) h = Math.imul(h ^ v.charCodeAt(i), 16777619)
  return `${v.length.toString(36)}.${(h >>> 0).toString(36)}`
}
function ponerTrozos(objetos, h, k, v) {
  const m = marca(v), mitad = Math.ceil(v.length / 2)
  objetos[h][k] = `${m}|${v.slice(0, mitad)}`
  objetos[h + HUECOS][k] = `${m}|${v.slice(mitad)}`
}
function unirTrozos(a, b) {
  const i = a.indexOf('|')
  if (i < 0) return a
  if (typeof b !== 'string' || b.slice(0, b.indexOf('|')) !== a.slice(0, i)) return null
  const v = a.slice(i + 1) + b.slice(i + 1)
  return marca(v) === a.slice(0, i) ? v : null
}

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
  // Un almacén principal (ajustes, datos globales, logros) y un hueco por partida guardada. Hooks
  // en número fijo: ALMACENES no cambia nunca.
  const almacenes = ALMACENES.map(nombre => ({ nombre, ...useStoreText(nombre, 'copia'), estado: useStoreStatus(nombre) }))
  const principal = almacenes[0].estado
  const abiertos = almacenes.map(a => a.estado.status === 'open')
  const enAlmacen = abiertos.every(Boolean) && almacenes.every(a => a.estado.canEdit !== false)
  // datos: la copia en memoria que lee el juego. leidos[i]: lo último leído o escrito en el
  // almacén i (texto y claves). hueco: en qué almacén está cada partida. modificadas: claves que el
  // juego cambió desde la última escritura. recientes: partidas en el orden en que se escribieron.
  const m = useRef({
    datos: new Map(), leidos: ALMACENES.map(() => ({ texto: null, objeto: {} })), hueco: new Map(),
    modificadas: new Set(), recientes: [], lecturas: ALMACENES.map(() => 0), leyendo: 0,
    sucio: false, temporizador: null, ultima: 0, bloqueados: new Set(), esperas: ALMACENES.map(() => null),
  })
  const escribir = useRef(null)
  escribir.current = almacenes.map(a => a.setText)
  // El vaciado al desmontar usa el estado actual de los almacenes, no el del primer render.
  const enAlmacenRef = useRef(enAlmacen)
  enAlmacenRef.current = enAlmacen
  // Aviso en pantalla cuando algo no se ha podido guardar.
  const [aviso, setAviso] = useState('')
  const avisar = t => setAviso(a => (a === t ? a : t))
  const [leidos, setLeidos] = useState(() => ALMACENES.map(() => false))
  const marcarLeido = i => setLeidos(l => (l[i] ? l : l.map((v, j) => v || j === i)))
  // Si el almacén no llega a abrir, se juega igual con la partida en memoria.
  const [sinEsperar, setSinEsperar] = useState(false)
  useEffect(() => { const t = setTimeout(() => setSinEsperar(true), 8000); return () => clearTimeout(t) }, [])

  // Rehace la copia en memoria con lo leído de todos los almacenes. Lo que el juego cambió y aún
  // no se ha escrito, y las partidas de esta sesión, se conservan encima.
  const combinar = () => {
    const st = m.current
    const nuevos = new Map()
    st.bloqueados = new Set()
    st.leidos.forEach((l, i) => {
      // Los segundos trozos se unen al leer el primero.
      if (i > HUECOS) return
      for (const [k, v] of Object.entries(l.objeto)) {
        if (!esPartida(k)) { nuevos.set(k, v); continue }
        const entera = unirTrozos(v, st.leidos[i + HUECOS]?.objeto[k])
        if (entera === null) {
          // Los dos trozos aún no coinciden (por ejemplo, llega de otro dispositivo un trozo antes
          // que el otro): se sigue usando la versión anterior y ese hueco no se escribe hasta que
          // coincidan, para no borrar la partida del almacén.
          console.warn('Pangea: partida incompleta en el almacén', k)
          st.bloqueados.add(i)
          if (st.datos.has(k)) { nuevos.set(k, st.datos.get(k)); st.hueco.set(k, i) }
          continue
        }
        nuevos.set(k, entera)
        st.hueco.set(k, i)
      }
    })
    for (const k of st.modificadas) {
      if (st.datos.has(k)) nuevos.set(k, st.datos.get(k))
      else nuevos.delete(k)
    }
    for (const k of st.recientes) if (st.datos.has(k) && !nuevos.has(k)) nuevos.set(k, st.datos.get(k))
    st.datos = nuevos
  }

  // Cada vez que llega texto nuevo de un almacén (al abrir, al terminar de sincronizar o desde otro
  // dispositivo) se incorpora a la copia en memoria.
  const textos = almacenes.map(a => a.text)
  useEffect(() => {
    const st = m.current
    almacenes.forEach((a, i) => {
      if (!abiertos[i] || a.text === st.leidos[i].texto) return
      const text = a.text
      anotar(`llega ${i}`, text)
      const lectura = ++st.lecturas[i]
      st.leyendo++
      descomprimir(text).finally(() => { st.leyendo-- }).then(t => {
        if (lectura !== st.lecturas[i]) return
        let objeto = {}
        try { objeto = t ? JSON.parse(t) : {} } catch (e) { console.error('Pangea: copia ilegible', a.nombre, e) }
        st.leidos[i] = { texto: text, objeto }
        combinar()
        // Si quedan cambios propios encima de lo leído, el almacén necesita una escritura más.
        if (st.modificadas.size) programar()
        // Un almacén vacío puede ser solo que aún no ha llegado el texto: se espera un momento.
        // Cada almacén tiene su propia espera: la lectura de otro no la cancela.
        clearTimeout(st.esperas[i])
        if (t) marcarLeido(i)
        else st.esperas[i] = setTimeout(() => marcarLeido(i), 1500)
      }).catch(e => { console.error('Pangea: no se pudo leer', a.nombre, e); marcarLeido(i) })
    })
  }, [...abiertos, ...textos])
  useEffect(() => () => m.current.esperas.forEach(clearTimeout), [])

  // Qué va a cada almacén: en el principal todo lo que no es una partida; en los huecos, las
  // partidas escritas más recientemente, cada una en su hueco de antes si lo tenía.
  const reparto = () => {
    const st = m.current
    const objetos = ALMACENES.map(() => ({}))
    const huecos = HUECOS
    for (const [k, v] of st.datos) if (!esPartida(k)) objetos[0][k] = v
    let quedan = st.recientes.filter(k => st.datos.has(k))
    // Sin partidas nuevas en esta sesión se conservan las que vinieron del almacén.
    for (const k of st.datos.keys()) if (esPartida(k) && !quedan.includes(k) && st.hueco.has(k)) quedan.unshift(k)
    quedan = quedan.slice(-huecos)
    // Un hueco con los trozos desparejados se deja como está en el almacén.
    const ocupados = new Set(st.bloqueados)
    for (const h of st.bloqueados) {
      objetos[h] = st.leidos[h].objeto
      objetos[h + HUECOS] = st.leidos[h + HUECOS].objeto
    }
    const sinHueco = []
    for (const k of quedan) {
      const h = st.hueco.get(k)
      if (st.bloqueados.has(h) && objetos[h][k] !== undefined) continue
      if (h > 0 && !ocupados.has(h)) { ocupados.add(h); ponerTrozos(objetos, h, k, st.datos.get(k)) }
      else sinHueco.push(k)
    }
    for (const k of sinHueco) {
      let h = 1
      while (ocupados.has(h)) h++
      if (h > HUECOS) break // sin hueco libre: sigue solo en memoria
      ocupados.add(h)
      ponerTrozos(objetos, h, k, st.datos.get(k))
      st.hueco.set(k, h)
    }
    return objetos
  }

  // Escribe en los almacenes que cambian, de forma síncrona. `forzar` (al cerrar la página) no
  // espera a una lectura en curso.
  const volcar = (forzar = false) => {
    const st = m.current
    if (st.temporizador) { clearTimeout(st.temporizador); st.temporizador = null }
    if (!st.sucio || !enAlmacenRef.current) return
    if (st.leyendo && !forzar) { st.temporizador = setTimeout(() => volcar(), 200); return }
    st.sucio = false
    st.ultima = performance.now()
    const objetos = reparto()
    const textos = objetos.map(o => JSON.stringify(o))
    // Un hueco (o el almacén principal) que no cabe no se escribe: así el almacén conserva la
    // versión anterior entera, y en pantalla se avisa de que la partida nueva no se ha guardado.
    const noCaben = new Set()
    textos.forEach((t, i) => {
      if (bytes(t) <= LIMITE_CAMPO) return
      noCaben.add(i)
      if (i > 0 && i <= HUECOS) noCaben.add(i + HUECOS)
      if (i > HUECOS) noCaben.add(i - HUECOS)
    })
    if (noCaben.size) {
      const partidas = [...noCaben].flatMap(i => Object.keys(objetos[i])).filter(esPartida).map(k => k.split('/').slice(1).join('/'))
      const kb = Math.max(...[...noCaben].map(i => Math.round(bytes(textos[i]) / 1024)))
      anotar('no-cabe', '', { almacenes: [...noCaben], partidas, kb })
      avisar(`No se ha podido guardar ${[...new Set(partidas)].join(', ') || 'la partida'}: un trozo ocupa ${kb} KB y el límite es 256 KB. Sigue en la memoria mientras no cierres Pangea.`)
    } else avisar('')
    objetos.forEach((objeto, i) => {
      if (noCaben.has(i)) return
      // Un almacén que aún no se ha leído no se pisa: su texto llegará y se combinará después.
      if (st.leidos[i].texto === null) { st.sucio = true; return }
      const texto = textos[i]
      if (texto === st.leidos[i].texto) return
      try {
        escribir.current[i](texto)
        st.leidos[i] = { texto, objeto }
        anotar(`${forzar ? 'escribe-al-cerrar' : 'escribe'} ${i}`, texto)
      } catch (e) {
        st.sucio = true
        anotar(`error ${i}`, texto, { error: String(e?.message ?? e) })
        avisar(`No se ha podido guardar en el espacio: ${String(e?.message ?? e)}`)
        console.error('Pangea: no se pudo guardar', ALMACENES[i], e)
      }
    })
    // Si algo no cabía, sus cambios siguen pendientes: una lectura posterior no debe devolver la
    // versión del almacén (por ejemplo, una partida que el juego ya había borrado).
    if (!st.leyendo && !st.sucio && !noCaben.size) st.modificadas.clear()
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
  // Lo cambiado antes de que los almacenes abrieran se escribe en cuanto abren.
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
      else st.hueco.delete(k)
    }
    st.modificadas.add(k)
    programar(k.startsWith('saves/'))
  }
  const partidas = () => new Set([...m.current.datos.keys()].map(k => k.split('/')).filter(p => p[0] === 'saves' && p.length > 2).map(p => p[1])).size
  return {
    // Con los almacenes abiertos se espera a haberlos leído; sin almacén (por ejemplo en un enlace
    // web) la partida vive solo en memoria.
    // Un almacén que aún está abriendo también se espera (como mucho 8 s), para que el juego no
    // arranque sin las partidas guardadas.
    listo: sinEsperar || almacenes.every((a, i) => abiertos[i] ? leidos[i] : (a.estado.status !== 'opening' && a.estado.status !== undefined)),
    estado: principal.status,
    enAlmacen,
    aviso,
    motivo: principal.reason,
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
const VERSION_MOTOR = '2026-12-07.11'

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
        {guardado.aviso && (
          <p role="alert" style={{ position: 'absolute', left: 12, right: 12, bottom: 12, margin: 0, padding: '0.5rem 0.75rem', borderRadius: 6, background: 'rgba(140, 24, 24, 0.92)', color: '#fff', fontSize: 14, zIndex: 2 }}>
            {guardado.aviso}
          </p>
        )}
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
