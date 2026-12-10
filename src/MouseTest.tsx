import { useEffect, useState } from 'react'
import { Crosshair } from 'lucide-react'
import { type MouseStep } from './model'
import { Modal } from './ui'

const LEFT = 1
const RIGHT = 2

export function MouseTest({ steps, label, close }: { steps: MouseStep[]; label: string; close: () => void }) {
  const [buttons, setButtons] = useState(0)
  const [distance, setDistance] = useState(0)
  const [finished, setFinished] = useState(false)
  const both = (buttons & (LEFT | RIGHT)) === (LEFT | RIGHT)
  const total = steps.reduce((sum, step) => sum + step.dy, 0)
  const scale = Math.min(3, 116 / total)

  useEffect(() => {
    const release = () => setButtons(0)
    window.addEventListener('blur', release)
    return () => window.removeEventListener('blur', release)
  }, [])

  useEffect(() => {
    if (!both) return
    setDistance(0)
    setFinished(false)

    const start = performance.now()
    let index = 0
    let offset = 0
    let frame = window.requestAnimationFrame(advance)
    function advance(now: number) {
      while (index < steps.length && steps[index]!.ms <= now - start) {
        offset += steps[index]!.dy
        index++
      }
      setDistance(offset)
      if (index < steps.length) frame = window.requestAnimationFrame(advance)
      else setFinished(true)
    }
    return () => window.cancelAnimationFrame(frame)
  }, [both, steps])

  return <Modal title="Prueba de clics" close={close}>
    <p><strong>{label}</strong><br />Mantené los dos clics sobre el recuadro para bajar la mira de prueba.</p>
    <div className="mouse-test-area" aria-label="Área de prueba de clics"
      onMouseDown={event => { event.preventDefault(); setButtons(event.buttons) }}
      onMouseUp={event => setButtons(event.buttons)}
      onMouseLeave={() => setButtons(0)}
      onContextMenu={event => event.preventDefault()}>
      <Crosshair className="mouse-test-origin" size={26} aria-hidden="true" />
      <Crosshair className="mouse-test-reticle" size={26} aria-hidden="true"
        style={{ transform: `translate(-50%, ${distance * scale}px)` }} />
    </div>
    <div className="mouse-test-readout">
      <span aria-live="polite">Izquierdo {buttons & LEFT ? 'presionado' : 'suelto'} · Derecho {buttons & RIGHT ? 'presionado' : 'suelto'}</span>
      <output aria-live="off">{distance} cuentas hacia abajo</output>
      <span role="status">{both ? finished ? 'Patrón completado' : 'En movimiento' : distance ? 'Detenido' : 'Esperando ambos clics'}</span>
    </div>
    <div className="dialog-actions"><button autoFocus className="button secondary" onClick={close}>Cerrar</button></div>
  </Modal>
}
