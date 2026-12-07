# Pangea

Pangea es una simulación de la Tierra en un recorrido de 750 millones de años: desde el
Paleozoico, hace 500 millones de años, hasta el futuro supercontinente Pangea 2, dentro de
250 millones. Los continentes se juntan y se separan, llegan las grandes extinciones conocidas
y las que nos depara el futuro, y el jugador, guardián de la vida, intenta que la biodiversidad
llegue a Pangea 2 y la sobreviva.

El juego se compila a WebAssembly y se juega dentro de un espacio de Kunobi.

> Estado: en desarrollo. Esta rama todavía es, en jugabilidad, Gaia Maker con el nombre Pangea
> y textos en español. Las reglas nuevas (reloj geológico, deriva continental, extinciones por
> eras y el guardián) llegan en las próximas versiones.

## Origen y créditos

Pangea es un fork de [Gaia Maker](https://github.com/garkimasera/gaia-maker), un juego de
simulación de planetas y terraformación escrito en Rust por **T. Okubo (garkimasera)**.
Todo el motor de simulación, la interfaz y los recursos de partida vienen de Gaia Maker.

## Licencia

- **Código:** GPL-3.0, la misma licencia que Gaia Maker. Ver [LICENSE](LICENSE).
- **Recursos de `assets/`:** CC BY 4.0, obra de T. Okubo para Gaia Maker, salvo las fuentes
  (M+ Fonts, licencia SIL OFL, ver `assets/fonts/OFL.txt`). Ver [assets/LICENSE](assets/LICENSE).
  Los recursos nuevos de Pangea se publicarán también con CC BY 4.0 y se indicarán aquí.
- Las imágenes y la música no libres de las versiones publicadas de Gaia Maker no están en
  este repositorio ni se usan en Pangea.

## Compilar

Escritorio:

```sh
cargo run --release
```

WebAssembly (para Kunobi):

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100
RUSTFLAGS='--cfg getrandom_backend="wasm_js"' \
  cargo build --release --target wasm32-unknown-unknown --features asset_tar
wasm-bindgen --target web --no-typescript --out-dir target/wasm-bindgen \
  target/wasm32-unknown-unknown/release/pangea.wasm
tar -cf assets.tar -C assets .
```

Cómo se empaqueta para el espacio de Kunobi: ver `build-tools/NOTAS.md` en el espacio Pangea.
