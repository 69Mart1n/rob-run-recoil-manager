import { useEffect, useRef, type ReactNode } from 'react'

export function Tag({ children, tone = 'neutral' }: { children: ReactNode; tone?: 'neutral' | 'good' | 'pending' | 'estimate' }) {
  return <span className={'tag ' + tone}><i />{children}</span>
}

export function Range({ label, value, change }: { label: string; value: number; change: (value: number) => void }) {
  return <label className="range-label">
    <span><strong>{label}</strong><output>{value} %</output></span>
    <input type="range" min="0" max="200" value={value}
      style={{ '--fill': value / 2 + '%' } as React.CSSProperties}
      onChange={event => change(event.currentTarget.valueAsNumber)} />
    <span className="range-ends"><small>0 %</small><small>100 %</small><small>200 %</small></span>
  </label>
}

interface NumberProps {
  label: string; value: number; change: (value: number) => void
  min: number; max: number; step?: number; unit?: string; required?: boolean
}

export function NumberField({ label, value, change, min, max, step = 1, unit, required = true }: NumberProps) {
  return <label className="number-field"><span>{label}</span><div className="input-wrap">
    <input type="number" required={required} value={Number.isNaN(value) ? '' : value}
      min={min} max={max} step={step} onChange={event => change(event.currentTarget.valueAsNumber)} />
    {unit && <small>{unit}</small>}
  </div></label>
}

export function Modal({ title, children, close }: { title: string; children: ReactNode; close: () => void }) {
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    ref.current?.showModal()
  }, [])
  return <dialog ref={ref} onCancel={event => { event.preventDefault(); close() }} aria-labelledby="dialog-title">
    <h2 id="dialog-title">{title}</h2>{children}
  </dialog>
}
