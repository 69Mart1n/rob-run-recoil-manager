import { ArrowDownToLine, ArrowUpRight, Crosshair, Gauge, Layers3, Save, Timer, Copy, Trash2 } from 'lucide-react'
import { Chart } from './Chart'
import { counts, cumulative, fmt, markLabel, matchesDevice, type Profile, type Settings, type Variant, type Weapon } from './model'
import { NumberField, Range, Tag } from './ui'

interface Props {
  weapon: Weapon; variant: Variant; settings: Settings; profile: Profile; profiles: Profile[]; busy: boolean
  choose: (id: number) => void; change: (value: Profile) => void; save: () => void
  duplicate: () => void; remove: () => void; exportFile: () => void
  simulate: () => void; copySource: () => void; dirty: boolean
}

export function Overview({ weapon, variant, settings, profile, profiles, busy, choose, change, save, duplicate,
  remove, exportFile, simulate, copySource, dirty }: Props) {
  const calibrated = counts(variant, profile.calibration)
  const pattern = variant.pattern ?? calibrated
  const total = pattern ? cumulative(pattern).at(-1) : null
  const unit = variant.pattern ? 'u. del gráfico' : 'cuentas'
  const stale = profile.calibration && !matchesDevice(settings, profile.calibratedWith)
  const willUseInitial = !profile.calibration || stale
  const stats = [
    { label: 'Cadencia', value: fmt(variant.rpm), unit: 'RPM', icon: Gauge },
    { label: 'Cargador', value: fmt(variant.magazine), unit: 'cartuchos', icon: Layers3 },
    { label: 'Dispersión inicial', value: variant.accuracy ? '±' + fmt(variant.accuracy.firstCm) : '—',
      unit: variant.accuracy ? 'cm · ADS a 10 m' : 'pendiente', icon: Crosshair },
    { label: 'Entre disparos', value: fmt(variant.shotMs), unit: 'ms', icon: Timer },
  ]
  return <>
    <section className="hero">
      <div className="hero-copy"><div className="weapon-class">{weapon.category}{variant.police && ' · Policía, ' + variant.police}</div>
        <h1>{weapon.name} <small>{markLabel(variant)}</small></h1>
        <p>{weapon.model ?? 'ROB RUN'}{weapon.model && ' · ROB RUN'}</p>
        <Tag tone="good">Cadencia y cargador verificados en fuentes</Tag>
      </div>
      <img className="hero-image" src={weapon.image} alt={weapon.name} />
    </section>
    <div className="stats">{stats.map(({ label, value, unit, icon: Icon }) =>
      <div className="stat" key={label}><Icon size={15} /><div><span>{label}</span>
        <strong>{value} <small>{unit}</small></strong></div></div>)}</div>
    <div className="overview-grid">
      <section className="panel">
        <header className="panel-header"><div><h2>Patrón de retroceso</h2><p>Trayectoria acumulada por disparo</p></div>
          <Tag tone={variant.pattern ? 'estimate' : (calibrated ? 'good' : 'pending')}>
            {variant.pattern ? 'Referencia publicada' : (calibrated ? 'Medición local' : 'Pendiente')}</Tag></header>
        <Chart unit={unit} series={pattern ? [{ name: markLabel(variant) + ' · ' + (variant.pattern ? 'patrón publicado' : 'muestra local'),
          color: '#d6d6d6', deltas: pattern }] : []} />
        <div className="measurements">
          <div><span>Horizontal final</span><strong>{total ? fmt(total[0]) : '—'} <small>{total ? unit : ''}</small></strong></div>
          <div><span>Vertical final</span><strong>{total ? fmt(total[1]) : '—'} <small>{total ? unit : ''}</small></strong></div>
          <div><span>Dispersión máxima</span><strong>{variant.accuracy ? '±' + fmt(variant.accuracy.maxCm) : '—'} <small>{variant.accuracy ? 'cm · ADS' : ''}</small></strong></div>
        </div>
        <div className="panel-footer"><button className="button subtle" onClick={copySource}>Copiar fuente <Copy size={13} /></button>
          <button className="button secondary" onClick={simulate}>Abrir simulador <ArrowUpRight size={15} /></button></div>
      </section>
      <section className="panel">
        <header className="panel-header"><div><h2>Perfil seleccionado</h2><p>{profiles.length} {profiles.length === 1 ? 'perfil en esta versión' : 'perfiles en esta versión'}</p></div>
          {dirty && <Tag tone="pending">Sin guardar</Tag>}</header>
        <form className="profile-form" onSubmit={event => { event.preventDefault(); save() }}>
          <label>Perfil
            <select value={profile.id} onChange={event => choose(Number(event.currentTarget.value))}>
              {profile.id === 0 && <option value={0}>Nuevo perfil</option>}
              {profiles.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
          </label>
          <label>Nombre del perfil<input value={profile.name} required maxLength={80}
            onChange={event => change({ ...profile, name: event.currentTarget.value })} /></label>
          <Range label="Intensidad de compensación" value={profile.intensity}
            change={intensity => change({ ...profile, intensity })} />
          <NumberField label="Intervalo de movimiento" value={profile.intervalMs} min={1} max={250} unit="ms"
            change={intervalMs => change({ ...profile, intervalMs })} />
          {variant.availability === 'unconfirmed' && <Tag tone="pending">Disponibilidad sin confirmar</Tag>}
          {!variant.automatic && <p className="field-help">Semiautomática · Simulación y registro de calibración</p>}
          {variant.automatic && willUseInitial && <>
            <NumberField label="Movimiento vertical inicial" value={profile.initialCounts ?? NaN} min={1}
              max={profile.continuous ? 50 : 32} unit="cuentas" required={false}
              change={value => change({ ...profile, initialCounts: Number.isFinite(value) ? value : null })} />
            {profile.continuous
              ? <p className="field-help">Cuentas cada {profile.intervalMs || '—'} ms, al 100 %, mientras mantenés ambos clics.</p>
              : <p className="field-help">Cuentas por intervalo entre disparos, al 100 %.</p>}
            {variant.initialCounts === null ? <p className="field-help">Valor pendiente. Ingresá tus cuentas de prueba o guardá una calibración.</p> : <p className="field-help">
              {weapon.id === 'kl-545' ? 'Referencia del usuario' : variant.pattern ? 'Ajuste inicial estimado' : 'Prueba manual · patrón pendiente'} · {variant.initialCounts} cuentas cada 10 ms
            </p>}
            {variant.initialCounts !== null && (!profile.continuous || profile.intervalMs !== 10 || profile.initialCounts !== variant.initialCounts || profile.intensity !== 100) && (
              <button type="button" className="button secondary"
                onClick={() => change({ ...profile, continuous: true, initialCounts: variant.initialCounts, intervalMs: 10, intensity: 100 })}>
                Usar ajuste inicial de {markLabel(variant)}
              </button>
            )}
          </>}
          <div className="calibration-summary">
            <Tag tone={profile.calibration && !stale ? 'good' : 'pending'}>
              {!willUseInitial ? 'Calibración guardada' : variant.automatic && profile.initialCounts !== null ? 'Ajuste inicial disponible' : 'Pendiente de calibración'}
            </Tag>
            <button type="button" className="button subtle" onClick={simulate}>Calibrar <ArrowUpRight size={14} /></button>
          </div>
          <button className="button secondary full" disabled={busy || !dirty}><Save size={16} />Guardar perfil</button>
        </form>
        <div className="panel-footer profile-actions">
          <button className="button subtle" onClick={duplicate} disabled={busy || !profile.id}><Copy size={15} />Duplicar</button>
          <button className="button subtle" onClick={exportFile} disabled={busy || !profile.id || dirty}><ArrowDownToLine size={15} />JSON</button>
          <button aria-label="Eliminar perfil" title="Eliminar perfil" className="button danger subtle" onClick={remove}
            disabled={busy || !profile.id}><Trash2 size={16} /></button>
        </div>
      </section>
    </div>
  </>
}
