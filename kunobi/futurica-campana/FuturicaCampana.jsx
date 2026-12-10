import React, { useEffect, useRef, useState } from 'react'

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

const caja = { position: 'relative', width: '100%', margin: '0 auto', height: 'clamp(420px, 76vh, 760px)', background: '#0d0d0d', borderRadius: 8, overflow: 'hidden' }
const capa = { position: 'absolute', inset: 0, display: 'grid', placeContent: 'center', justifyItems: 'center', gap: 12, color: '#f3ead7', textAlign: 'center', padding: 16 }

// Un solo motor por visor. Bevy no se puede volver a arrancar en la misma página: tras cerrar
// la app, sus manejadores de eventos siguen vivos y fallan («Unreachable code»). Así que el motor
// se crea una vez, con su propio lienzo, y se guarda en globalThis: «Salir» y salir de la página
// solo lo pausan, y «Jugar» lo retoma; al volver a la página se reutiliza el mismo lienzo.
// Cambia con cada versión del motor publicada en el espacio: un motor de una versión anterior que
// siga vivo en el visor no se reutiliza.
const VERSION_MOTOR = 'futurica-campana-01'

function motorGlobal(wasm) {
  const clave = `${VERSION_MOTOR} ${wasm}`
  const previo = globalThis.__pangeaMotorFuturica
  if (previo && previo.clave !== clave) {
    pausarMotor(previo, true)
    previo.lienzo?.remove()
    globalThis.__pangeaMotorFuturica = null
  }
  return (globalThis.__pangeaMotorFuturica ??= {
    clave,
    control: { estado: 1 },
    audios: new Set(),
    lienzo: null,
    arranque: null, // promesa del arranque, o null si no ha arrancado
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

export function FuturicaCampana({ glue, wasm, recursos }) {
  const motor = motorGlobal(wasm)
  const [estado, setEstado] = useState(() => (motor.arranque ? 'pausa' : 'inactivo'))
  const [mensaje, setMensaje] = useState('')
  const jugando = useRef(false)
  jugando.current = estado === 'jugando'

  if (globalThis.pangeaKunobi?.motor !== motor) {
    globalThis.pangeaKunobi = {
      motor,
      sinGuardados: true,
      leer: () => null,
      escribir: () => {},
      borrar: () => {},
      claves: () => [],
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
                <button type="button" onClick={jugar} style={{ padding: '0.55rem 1.5rem', borderRadius: 8, background: '#e0b46b', color: '#1b140c', fontWeight: 700, cursor: 'pointer' }}>
                  {estado === 'error' ? 'Reintentar' : estado === 'pausa' ? 'Continuar' : 'Jugar'}
                </button>
              </>
            )}
          </div>
        )}
      </div>
      <p style={{ textAlign: "center" }}><small>Copia de prueba sin guardados ni métricas compartidas.</small></p>
    </section>
  )
}
