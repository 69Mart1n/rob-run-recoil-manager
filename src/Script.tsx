import { useEffect, useState } from 'react'
import { ArrowDownToLine, ArrowUpRight, Braces, Clipboard, Mouse, Terminal } from 'lucide-react'
import { api, defaultOptions, errorText, matchesDevice, type Options, type Profile, type Settings, type Trigger } from './model'
import { Range, Tag } from './ui'

interface Props {
  profile: Profile; profiles: Profile[]; settings: Settings; choose: (id: number) => void
  calibrate: () => void; report: (message: string, error?: boolean) => void
  automatic: boolean
}

export function Script({ profile, profiles, settings, choose, calibrate, report, automatic }: Props) {
  const [options, setOptions] = useState<Options>(defaultOptions)
  const [intensity, setIntensity] = useState(profile.intensity)
  const [result, setResult] = useState<{ key: string; code: string; issue: string }>()
  const [busy, setBusy] = useState(false)
  const ready = automatic && matchesDevice(settings, profile.calibratedWith) && !!profile.calibration
  const key = JSON.stringify([profile, intensity, options, ready])
  const code = result?.key === key ? result.code : ''
  const issue = result?.key === key ? result.issue : ''

  useEffect(() => {
    if (!ready) return
    let disposed = false
    api.previewLua({ ...profile, intensity }, options).then(
      code => { if (!disposed) setResult({ key, code, issue: '' }) },
      error => { if (!disposed) setResult({ key, code: '', issue: errorText(error) }) },
    )
    return () => { disposed = true }
  }, [intensity, key, options, profile, ready])

  async function exportFile() {
    setBusy(true)
    try {
      if (await api.exportLua({ ...profile, intensity }, options)) report('Script Lua exportado.')
    } catch (error) { report(errorText(error), true) }
    finally { setBusy(false) }
  }

  return <>
    <div className="page-heading"><div><h1>Generador Lua</h1><p>Exportá el perfil de la versión seleccionada para el editor de G HUB.</p></div>
      <Tag tone={code ? 'good' : ready ? 'estimate' : 'pending'}>{code ? 'Sintaxis Lua 5.4 válida' : ready ? 'Vista previa' : automatic ? 'Requiere calibración' : 'Semiautomática'}</Tag></div>
    <div className="overview-grid script-grid">
      <section className="panel">
        <header className="panel-header"><div><h2>Vista previa</h2><p>{profile.name}</p></div><Braces size={20} /></header>
        {code ? <pre className="code" tabIndex={0} aria-label="Código Lua generado"><code>{code}</code></pre>
          : <div className="chart-empty code-empty"><Terminal size={34} strokeWidth={1.2} />
            <strong>{issue ? 'Revisá la configuración' : ready ? 'Validando código…' : 'Sin código para mostrar'}</strong>
            <span>{issue || (ready ? 'Generando la vista previa.' : automatic
              ? 'Guardá una calibración con los ajustes actuales del mouse.'
              : 'El generador de secuencias de compensación está disponible para armas automáticas.')}</span>
            {automatic && !ready && <button className="button secondary" onClick={calibrate}>Abrir calibración <ArrowUpRight size={15} /></button>}
          </div>}
        <div className="panel-footer">
          <button className="button secondary" disabled={!code || busy} onClick={async () => {
            try { await navigator.clipboard.writeText(code); report('Código copiado.') }
            catch { report('No se pudo acceder al portapapeles.', true) }
          }}><Clipboard size={15} />Copiar código</button>
          <button className="button primary" disabled={!code || busy} onClick={exportFile}><ArrowDownToLine size={16} />Exportar .lua</button>
        </div>
      </section>
      <section className="panel">
        <header className="panel-header"><div><h2>Controles de G HUB</h2><p>{settings.mouse}</p></div><Mouse size={19} /></header>
        <div className="profile-form">
          <label>Perfil de la versión
            <select value={profile.id} onChange={event => choose(Number(event.currentTarget.value))}>
              {profile.id === 0 && <option value={0}>{profile.name}</option>}
              {profiles.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
          </label>
          <label>Activar y desactivar<select value={options.trigger}
            onChange={event => setOptions({ ...options, trigger: event.currentTarget.value as Trigger })}>
            <option value="mouse4">Botón lateral 4</option>
            <option value="mouse5">Botón lateral 5</option>
            <option value="scrollLock">Bloq Despl activo</option>
            <option value="capsLock">Bloq Mayús activo</option>
            <option value="numLock">Bloq Num activo</option>
          </select></label>
          <Range label="Intensidad para este script" value={intensity} change={setIntensity} />
          <label className="check"><input type="checkbox" checked={options.requireAds}
            onChange={event => setOptions({ ...options, requireAds: event.currentTarget.checked })} />Requerir clic derecho (ADS)</label>
          <p className="field-help">En G HUB, abrí Scripts en un perfil local e importá o pegá el Lua. Mantené presionado el clic izquierdo para iniciar la secuencia.</p>
          <p className="field-help">Los botones laterales alternan el estado. Las teclas de bloqueo usan su estado encendido. Probá el botón en el editor de tu dispositivo.</p>
        </div>
      </section>
    </div>
  </>
}
