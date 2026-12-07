# Bot de guardado

Prueba el ciclo guardar → recargar → continuar con `kunobi/Pangea.jsx` fuera de Kunobi.
`kunobi-mock.js` imita los LiveStores con localStorage (abren tarde y rechazan textos de más
de `window.__limite` caracteres, 300 000 por defecto).

```sh
npm i react@18 react-dom@18 esbuild playwright
cp ../../kunobi/Pangea.jsx . && npx esbuild entry.jsx --bundle --format=esm --alias:kunobi=./kunobi-mock.js --jsx=automatic --outfile=www/app.js
cp ../../dist/kunobi/assets/* www/   # más un index.html con <div id="root"> y <script type="module" src="app.js">
(cd www && python3 -m http.server 8765 &)
node bot.js   # deja capturas a-guardado.png (antes) y c-continuar.png (después de recargar)
```
