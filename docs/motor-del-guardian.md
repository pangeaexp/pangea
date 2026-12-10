# Motor de las demostraciones del Guardián

El código de la misión y del mapa de riesgo se porta desde la línea local que
contenía la versión del Guardián publicada en diciembre (e3b5cc9 a 228805e).
Se conserva el inspector de la campaña, sin recuperar su implementación antigua.
Ambas demostraciones se limitan a la característica opcional `guardian_demo`.

- La misión de 100 años sigue siendo una pantalla aislada, con sus dos
  intervenciones y el balance por zona. El contenido se centra; los dos
  bosques se comparan lado a lado en una vista ancha y se apilan en una
  estrecha. «Volver al menú» queda fuera del área que se desplaza.
- El mapa sintético de los dos zorros se abre desde el menú sin leer un
  guardado. `lab/guardian-riesgo.msgpack` es el planeta ficticio que ya se usaba
  en esa página, sin el encabezado ni los metadatos de guardado de Kunobi.
  El reloj queda pausado y no se escribe un guardado. Las intervenciones
  demostrativas son inmediatas y no cambian la mecánica de la campaña.
  El inspector nombra el hábitat, el rumbo y la aptitud del destino vecino;
  las coordenadas exactas se conservan al pasar el puntero por la recomendación.
- El visor de prueba independiente y el del ensayo no abren almacenes
  compartidos ni esperan a que estén disponibles. Declaran `sinGuardados` en
  el puente web para ocultar el aviso de guardado y los controles Guardar/
  Cargar. La campaña conserva sus controles. El ejecutable nativo de la
  demostración usa otro directorio de datos.
- La combinación con `futurica_lab` permite entrar también al ensayo desde
  el mismo menú. En una vista estrecha el ensayo empieza con el minimapa
  plegado para dejar a la vista su acceso. El aviso ajusta el ancho y hace
  desplazable el texto sin esconder «Continuar».
  Esta rama no cambia la navegación del espacio publicado
  ni da por resuelta la transición desde otra página o espacio de Kunobi.

```sh
cargo test --release --features guardian_demo,futurica_lab --bin pangea
cargo build --profile wasm-release --target wasm32-unknown-unknown --features asset_tar,guardian_demo,futurica_lab
```

Para el visor de prueba, genera el JS con wasm-bindgen (versión del lockfile),
comprime el wasm con gzip y copia ambos, más el tar.gz de `assets/`, a
`kunobi/guardian-demo/assets/`. No se versionan los binarios del motor.

## Regresión de arranque del visor

`node --test kunobi/guardian-demo/arranque.test.mjs` prueba que salir durante
la descarga o antes del último cuadro no inicia Bevy sin lienzo; al volver
se reutiliza el módulo preparado y no se arranca una segunda instancia.
El visor compila e instancia el WebAssembly de forma asíncrona para que el
límite de las instancias síncronas del navegador no bloquee el motor.
La función de arranque de wasm-bindgen se llama después de volver a
comprobar el lienzo y sin ceder el control entre ambas operaciones.
