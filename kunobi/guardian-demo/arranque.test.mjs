import { test } from 'node:test'
import assert from 'node:assert/strict'
import { arrancarGuardian } from './arranque.js'

function pendiente() {
  let resolver
  const promesa = new Promise(resolve => { resolver = resolve })
  return { promesa, resolver }
}

test('salir durante la preparación no arranca; al volver reutiliza la descarga', async () => {
  const motor = {}
  const carga = pendiente()
  let montado = true
  let descargas = 0
  let inicios = 0
  const paso = {
    montado: () => montado,
    preparar: () => { descargas++; return carga.promesa },
    siguienteCuadro: async () => {},
    iniciar: async modulo => { assert.equal(modulo, 'wasm'); inicios++ },
  }
  const primera = arrancarGuardian(motor, paso)
  montado = false
  carga.resolver('wasm')
  assert.equal(await primera, false)
  assert.equal(inicios, 0)
  assert.equal(await arrancarGuardian(motor, { ...paso, montado: () => true }), true)
  assert.deepEqual([descargas, inicios], [1, 1])
})

test('salir durante el último cuadro impide arrancar sin lienzo', async () => {
  const motor = {}
  const cuadro = pendiente()
  const espera = pendiente()
  let montado = true
  const intento = arrancarGuardian(motor, {
    montado: () => montado,
    preparar: async () => 'wasm',
    siguienteCuadro: () => { espera.resolver(); return cuadro.promesa },
    iniciar: async () => assert.fail('No debe inicializar sin lienzo'),
  })
  await espera.promesa
  montado = false
  cuadro.resolver()
  assert.equal(await intento, false)
  assert.equal(motor.arranque, undefined)
})

test('arranque continuo y reapertura reutilizan una sola instancia de Bevy', async () => {
  const motor = {}
  let inicios = 0
  const paso = {
    montado: () => true,
    preparar: async () => 'wasm',
    siguienteCuadro: async () => {},
    iniciar: async () => { inicios++ },
  }
  assert.deepEqual(await Promise.all([arrancarGuardian(motor, paso), arrancarGuardian(motor, paso)]), [true, true])
  assert.equal(await arrancarGuardian(motor, paso), true)
  assert.equal(inicios, 1)
})

test('una descarga fallida se puede reintentar', async () => {
  const motor = {}
  let descargas = 0
  const paso = {
    montado: () => true,
    preparar: async () => {
      if (++descargas === 1) throw Error('fallo de descarga')
      return 'wasm'
    },
    siguienteCuadro: async () => {},
    iniciar: async () => {},
  }
  await assert.rejects(arrancarGuardian(motor, paso), /fallo de descarga/)
  assert.equal(await arrancarGuardian(motor, paso), true)
  assert.equal(descargas, 2)
})
