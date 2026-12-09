# Futúrica: ensayar dos futuros

Experimental. Solo se compila con `futurica_lab`; no se activa en el
binario normal. En Kunobi la página de prueba no declara almacenes ni
guarda. El binario nativo experimental usa su propio directorio de datos
y el planeta ficticio no se puede guardar.

1. Abre **Ensayar dos futuros · prueba** desde el menú.
2. Cierra el aviso de la sexta extinción. No avances el reloj.
3. Con la población fijada, pulsa **Ensayar dos futuros** en el panel derecho.
4. Compara los tres indicadores en la casilla del refugio y vuelve al mapa.

Los dos futuros copian el mismo planeta y el estado del motor, incluido su
generador aleatorio. Uno no añade intervenciones, el otro abre un corredor
hacia un refugio existente. Las transiciones de bioma reciben los mismos
sorteos por casilla y ciclo. El resto del motor puede consumir los sorteos
en distinto orden una vez que las ramas divergen. Cada cuadro calcula como
máximo un ciclo y se puede cancelar.

Se mide: presencia en el destino en algún ciclo **anterior** al golpe,
presencia protegida justo al llegar el golpe, y presencia cinco ciclos
después. No se sigue a un individuo ni se estima una probabilidad.

`lab/futurica-tierra.msgpack` es un mapa sintético de la Tierra preparado
con el generador del juego en el ciclo anterior al aviso; no procede de
ninguna partida de usuario. El laboratorio refuerza los dos refugios y
coloca las dos poblaciones ficticias en el ciclo del aviso.

```sh
cargo test --release --features futurica_lab --bin pangea
cargo build --profile wasm-release --target wasm32-unknown-unknown --features asset_tar,futurica_lab
```

Para Kunobi, ejecuta wasm-bindgen (versión del lockfile) con
`--target web --no-typescript --out-name pangea`, comprime el wasm con gzip
y copia `pangea.js`, `pangea_bg.wasm.gz` y el tar.gz de `assets/` bajo
`kunobi/futurica-campana/assets/`. Usa el `index.mdx` de esa carpeta como
página independiente del juego normal. No hay binarios web en el PR.
