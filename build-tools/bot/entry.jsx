import React from 'react'
import { createRoot } from 'react-dom/client'
import { Pangea } from './Pangea.jsx'
const glue = await (await fetch('pangea.js')).text()
createRoot(document.getElementById('root')).render(<div style={{width:1110,margin:'129px 0 0 85px'}}><Pangea glue={glue} wasm="pangea_bg.wasm.gz" recursos="assets.tar.gz" /></div>)
