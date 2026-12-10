// La preparación se puede reutilizar incluso si se desmonta la página;
// Bevy solo arranca desde un montaje que tenga su lienzo en el documento.
export async function arrancarGuardian(motor, { montado, preparar, siguienteCuadro, iniciar }) {
  if (!montado()) return false
  if (!motor.arranque) {
    const preparacion = motor.preparacion ??= preparar()
    let recursos
    try {
      recursos = await preparacion
    } catch (error) {
      if (motor.preparacion === preparacion) motor.preparacion = null
      throw error
    }
    if (!montado()) return false
    await siguienteCuadro()
    if (!montado()) return false
    motor.arranque ??= iniciar(recursos)
  }
  const arranque = motor.arranque
  try {
    await arranque
  } catch (error) {
    if (motor.arranque === arranque) motor.arranque = null
    throw error
  }
  return montado()
}
