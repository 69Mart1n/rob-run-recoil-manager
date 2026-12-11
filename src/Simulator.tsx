import { useEffect, useState } from 'react'
import { Activity, CircleHelp, Play, Save, Square } from 'lucide-react'
import { Chart, type Series } from './Chart'
import { counts, errorText, markLabel, matchesDevice, parseManual, type Calibration, type Point, type Profile, type Settings, type Variant, type Weapon } from './model'
import { NumberField, Range, Tag } from './ui'

const colors = ['#d6d6d6', '#9cb9cf', '#c9ab8b']

interface Props {
  weapon: Weapon; variant: Variant; profile: Profile; settings: Settings; busy: boolean; peers: Profile[]
  save: (profile: Profile) => void
}

export function Simulator({ weapon, variant, profile, settings, busy, peers, save }: Props) {
  const initial = profile.calibration
  const [mode, setMode] = useState<'scaled' | 'manual'>(initial?.kind ?? (variant.pattern ? 'scaled' : 'manual'))
  const [x, setX] = useState(initial?.kind === 'scaled' ? initial.x : NaN)
  const [y, setY] = useState(initial?.kind === 'scaled' ? initial.y : NaN)
  const [text, setText] = useState(initial?.kind === 'manual' ? initial.deltas.map(pair => pair.join('; ')).join('\n') : '')
  const [intensity, setIntensity] = useState(profile.intensity)
  const [interval, setIntervalMs] = useState(profile.intervalMs)
  const [view, setView] = useState<'single' | 'compare'>('single')
  const [step, setStep] = useState<number>()
  const [formError, setFormError] = useState('')
  let calibration: Calibration | null = null
  let issue = ''
  if (mode === 'scaled' && Number.isFinite(x) && Number.isFinite(y) && Math.abs(x) <= 100 && Math.abs(y) <= 100 && (x !== 0 || y !== 0)) {
    calibration = { kind: 'scaled', x, y }
  } else if (mode === 'manual' && text.trim()) {
    try { calibration = { kind: 'manual', deltas: parseManual(text, variant.magazine - 1) } }
    catch (error) { issue = errorText(error) }
  }
  const deltas = counts(variant, calibration) ?? variant.pattern
  const residual = (deltas ?? []).map(([dx, dy]): Point => [dx, dy - Math.min(dy, 0) * intensity / 100])
  const published = weapon.variants.some(v => v.pattern)
  const series: Series[] = view === 'compare'
    ? weapon.variants.flatMap((v, i) => {
      const peer = peers.find(item => item.variant === v.id)
      const local = v.id === variant.id ? calibration : peer && matchesDevice(settings, peer.calibratedWith) ? peer.calibration : null
      const trace = published ? v.pattern : counts(v, local)
      return trace ? [{ name: markLabel(v), color: colors[i]!, deltas: trace }] : []
    })
    : deltas ? [{ name: 'Retroceso', color: '#9cb9cf', deltas },
      ...(variant.automatic ? [{ name: 'Con compensación', color: '#d6d6d6', deltas: residual }] : [])] : []
  const rounds = Math.max(0, ...series.map(line => line.deltas.length + 1))
  const playing = step !== undefined && step < rounds
  useEffect(() => {
    if (!playing) return
    const timeout = window.setTimeout(() => setStep(previous => (previous ?? 0) + 1), variant.shotMs)
    return () => window.clearTimeout(timeout)
  }, [playing, step, variant.shotMs])

  function commit() {
    if (!calibration) {
      setFormError(issue || 'Ingresá una calibración válida para poder guardarla.')
      return
    }
    setFormError('')
    save({ ...profile, intensity, intervalMs: interval, calibration, calibratedWith: settings })
  }

  return <>
    <div className="page-heading"><div><h1>Simulador</h1><p>{weapon.name} {markLabel(variant)} · {profile.name}</p></div>
      <Tag tone={calibration ? 'good' : 'estimate'}>{calibration ? 'Muestra de calibración' : 'Simulación de referencia'}</Tag></div>
    <div className="overview-grid">
      <section className="panel sim-chart">
        <header className="panel-header"><div><h2>Trayectoria</h2><p>Desplazamiento acumulado desde la mira</p></div>
          <Activity size={19} /></header>
        <div className="switch-row" aria-label="Vista de trayectoria">
          <button className={'button ' + (view === 'single' ? 'selected' : 'subtle')} aria-pressed={view === 'single'}
            onClick={() => { setView('single'); setStep(undefined) }}>{variant.automatic ? 'Compensación' : 'Retroceso'}</button>
          {weapon.variants.length > 1 && <button className={'button ' + (view === 'compare' ? 'selected' : 'subtle')} aria-pressed={view === 'compare'}
            onClick={() => { setView('compare'); setStep(undefined) }}>Comparar variantes</button>}
        </div>
        <Chart series={series} unit={(view === 'compare' ? published : !calibration) ? 'u. del gráfico' : 'cuentas'} limit={step} />
        <div className="panel-footer">
          <span className="muted">{step ? 'Disparo ' + step + ' de ' + rounds : rounds ? rounds + ' disparos' : 'Sin trayectoria'}</span>
          <button className="button secondary" disabled={!rounds}
            onClick={() => setStep(playing ? undefined : 1)}>{playing ? <Square size={14} /> : <Play size={14} />}
            {playing ? 'Detener' : 'Reproducir'}</button>
        </div>
        <p className="note"><CircleHelp size={15} />
          {view === 'compare' ? (published ? 'La comparación usa la misma escala para las versiones con patrón publicado.'
            : 'La comparación muestra las versiones con mediciones compatibles con el dispositivo actual.')
            : variant.automatic ? 'La simulación del control directo aplica únicamente compensación vertical hacia abajo.'
              : 'La trayectoria de esta semiautomática se puede registrar con una muestra manual.'}</p>
      </section>
      <section className="panel">
        <header className="panel-header"><div><h2>Calibración</h2><p>{settings.mouse} · {settings.dpi} DPI</p></div></header>
        <form className="profile-form" onSubmit={event => { event.preventDefault(); commit() }}
          onChange={() => setFormError('')}>
          <label>Método<select value={mode} onChange={event => {
            setMode(event.currentTarget.value === 'scaled' ? 'scaled' : 'manual'); setStep(undefined)
          }}>
            {variant.pattern && <option value="scaled">Escalar patrón publicado</option>}
            <option value="manual">Ingresar muestra manual</option>
          </select></label>
          {mode === 'scaled' ? <><div className="fields-2">
            <NumberField label="Factor horizontal" value={x} change={setX} min={-100} max={100} step={0.001} />
            <NumberField label="Factor vertical" value={y} change={setY} min={-100} max={100} step={0.001} />
          </div><p className="field-help">Cuentas del mouse por unidad del gráfico. Ingresá un factor medido en cada eje.</p></>
          : <label>Desplazamientos X; Y <textarea value={text} required maxLength={8000} rows={6} spellCheck={false}
            onChange={event => setText(event.currentTarget.value)} placeholder={'X; Y (una fila por intervalo entre disparos)'} />
            <small className="field-help">Cuentas relativas al disparo anterior, X+ derecha y Y+ abajo. Hasta {variant.magazine - 1} filas.</small></label>}
          <Range label="Intensidad de compensación" value={intensity} change={setIntensity} />
          <NumberField label="Intervalo de movimiento" value={interval} change={setIntervalMs} min={1} max={250} unit="ms" />
          {(formError || issue) && <p role="alert" className="field-error">{formError || issue}</p>}
          <button className="button primary full" disabled={busy}><Save size={16} />Guardar calibración</button>
        </form>
      </section>
    </div>
  </>
}
