# Corredores experimentales en el Antropoceno

En la Tierra, pulsa una casilla del mapa con el cursor normal para fijarla
en el inspector «Riesgo de la fauna». La casilla no cambia al llevar el
cursor al panel; pulsa otra casilla o usa «Soltar» para volver a seguirlo.
«Abrir corredor» cuesta 15 de energía y requiere un destino vecino más
apto y libre.
El corredor dura 80 ciclos, y hay como máximo cinco activos. Al abrirlo no se
mueve ningún animal. Primero se aplican el crecimiento y las bajas de la
población en su casilla. Si esa población supera el sorteo normal de
movimiento, el corredor da preferencia al destino mientras siga libre y apto.
No añade una segunda oportunidad ni se vuelve a actualizar la población al
llegar. Las partidas anteriores empiezan sin corredores.

El corredor no da protección directa frente a la extinción. Si la población
llega a tiempo a un bosque o arrecife ya reforzado, recibe la protección
existente. Reforzar sigue usando las reglas de la campaña, no la recuperación
instantánea de biomasa de la demo.

## Prueba controlada de la sexta extinción

Se parte de la misma Tierra sintética un ciclo antes del aviso, con la
posición y las condiciones locales controladas. Se avanza el reloj geológico
hasta el evento; se ejercita una actualización normal de animales antes del
golpe. En este control se fuerza el intento con corredor y se suprime el
paseo sin él para aislar la exposición, no para estimar la tasa de llegada.

| Intervención | Casilla al inicio del evento | Multiplicador del golpe |
| --- | --- | ---: |
| Ninguna | Origen | 1 |
| Solo refugio en el destino | Origen | 1 |
| Solo corredor | Destino | 1 |
| Corredor y refugio en el destino | Destino protegido | 0,5 |

La prueba comprueba la protección antes del sorteo de bajas; no informa que
un zorro concreto sobreviva. Queda por ajustar la frecuencia real de llegada
y el coste con partidas más amplias, y decidir si se dibuja la ruta en el mapa.

## Preferencia temporal durante el aviso

Desde el aviso de la sexta extinción hasta antes del golpe, la población
protegida conserva su refugio frente a una salida a una casilla igual o menos
apta. Puede salir hacia un hábitat mejor y no se restringe el movimiento
dentro de un refugio ni después del evento. Las rutas que favorecen llegar
a una casilla estrictamente mejor siguen funcionando. Esta regla no cambia
el riesgo del evento ni el formato de guardado del prototipo.

## Medición repetida con el motor completo

Tierra sintética con clima y agua activos. Se usaron dos rutas de tierra
firme: (28,48) → (29,49) y (103,48) → (104,49), 256 semillas iguales por
ruta y tratamiento, un refugio activo y el peso normal de movimiento (0,2
cada cinco ciclos). Se midió desde el ciclo 11.079 hasta el 11.119 inclusive;
el golpe ocurre en el 11.120. No se inundaron los extremos de las rutas.

| Con el mismo refugio | Llegó antes del evento | Presente justo antes |
| --- | ---: | ---: |
| Sin corredor, con preferencia | 242/512 | 233/512 |
| Con corredor y preferencia | 438/512 | 408/512 |
| Con corredor, sin preferencia | 445/512 | 386/512 |

«Presente» significa que queda al menos una población de zorro en el área
protegida antes de resolver el golpe. No mide supervivencia ni generaliza a
otras rutas. Estos resultados sustituyen a los del prototipo anterior, que
podía dar un intento adicional y omitir la demografía de una actualización.
