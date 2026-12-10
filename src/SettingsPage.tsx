import { useState } from 'react'
import { Mouse, Save, Settings2 } from 'lucide-react'
import { type Settings } from './model'
import { NumberField, Tag } from './ui'

export function SettingsPage({ settings, save, busy }: { settings: Settings; save: (data: Settings) => void; busy: boolean }) {
  const [form, setForm] = useState(settings)
  const field = (key: keyof Omit<Settings, 'mouse'>) => (value: number) => setForm({ ...form, [key]: value })
  return <>
    <div className="page-heading"><div><h1>Ajustes</h1><p>Configuración del mouse y sensibilidad usada para calibrar.</p></div><Tag tone="good">Almacenamiento local</Tag></div>
    <section className="panel settings-panel">
      <header className="panel-header"><div><h2>Dispositivo</h2><p>Ajustes de referencia</p></div><Mouse size={21} /></header>
      <form className="profile-form" onSubmit={event => { event.preventDefault(); save(form) }}>
        <label>Modelo de mouse<input required value={form.mouse} maxLength={80}
          onChange={event => setForm({ ...form, mouse: event.currentTarget.value })} /></label>
        <div className="fields-2">
          <NumberField label="Resolución" unit="DPI" value={form.dpi} change={field('dpi')} min={1} max={50000} />
          <NumberField label="Frecuencia" unit="Hz" value={form.pollingHz} change={field('pollingHz')} min={1} max={8000} />
          <NumberField label="Sensibilidad general" value={form.sensitivity} change={field('sensitivity')} min={0.001} max={100} step={0.001} />
          <NumberField label="Sensibilidad ADS" value={form.ads} change={field('ads')} min={0.001} max={100} step={0.001} />
          <NumberField label="Intervalo para perfiles nuevos" unit="ms" value={form.intervalMs} change={field('intervalMs')} min={1} max={250} />
        </div>
        <p className="note"><Settings2 size={16} />Si cambia el dispositivo, los DPI, la frecuencia o la sensibilidad, revisá la calibración antes de volver a exportar.</p>
        <button className="button primary" type="submit" disabled={busy || JSON.stringify(settings) === JSON.stringify(form)}>
          <Save size={16} />Guardar ajustes</button>
      </form>
    </section>
  </>
}
