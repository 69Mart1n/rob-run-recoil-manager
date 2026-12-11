import { useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { Activity, AlertCircle, ArrowUpToLine, Boxes, Braces, CheckCircle2, ChevronRight, HardDrive, Mouse, Plus, Power, Save, Search, Settings2, X } from 'lucide-react'
import { api, catalog, errorText, fmt, markLabel, matchesDevice, newProfile, type MouseStatus, type MousePlan, type Profile, type Settings, type Variant, type Weapon } from './model'
import { Overview } from './Overview'
import { Simulator } from './Simulator'
import { Script } from './Script'
import { SettingsPage } from './SettingsPage'
import { Modal, Tag } from './ui'
import { MouseTest } from './MouseTest'
import './style.css'

type Page = 'catalog' | 'simulator' | 'lua' | 'settings'
type Notice = { text: string; error: boolean }

const pages = [
  { id: 'catalog', name: 'Armas y perfiles', icon: Boxes },
  { id: 'simulator', name: 'Simulador', icon: Activity },
  { id: 'lua', name: 'Generador Lua', icon: Braces },
  { id: 'settings', name: 'Ajustes', icon: Settings2 },
] as const

function App() {
  const [settings, setSettings] = useState<Settings>()
  const [profiles, setProfiles] = useState<Profile[]>([])
  const [weapon, setWeapon] = useState(catalog[0]!)
  const [variant, setVariant] = useState(catalog[0]!.variants[0])
  const [drafts, setDrafts] = useState<Record<string, Profile>>({})
  const [selected, setSelected] = useState<Record<string, number>>({})
  const [page, setPage] = useState<Page>('catalog')
  const [query, setQuery] = useState('')
  const [notice, setNotice] = useState<Notice>()
  const [busy, setBusy] = useState(false)
  const [confirm, setConfirm] = useState<Profile>()
  const [startupError, setStartupError] = useState('')
  const [mouse, setMouse] = useState<MouseStatus | null>(null)
  const [mouseTest, setMouseTest] = useState<{ plan: MousePlan; label: string }>()
  const mouseRevision = useRef(0)
  const monitoringMouse = mouse !== null
  useEffect(() => {
    api.snapshot().then(response => { setSettings(response.settings); setProfiles(response.profiles) },
      error => setStartupError(errorText(error)))
    void api.mouseStatus().then(status => { if (mouseRevision.current === 0) setMouse(status) }, () => {})
  }, [])
  useEffect(() => {
    if (!monitoringMouse) return
    let disposed = false
    const timer = window.setInterval(() => {
      if (document.hidden) return
      const revision = mouseRevision.current
      void api.mouseStatus().then(status => {
        if (!disposed && revision === mouseRevision.current) setMouse(status)
      }, () => {})
    }, 450)
    const onCapsLock = (event: KeyboardEvent) => {
      if (!event.repeat && (event.key === 'CapsLock' || event.code === 'CapsLock')) {
        void api.toggleMouse().catch(() => {})
      }
    }
    window.addEventListener('keydown', onCapsLock)
    return () => {
      disposed = true
      window.clearInterval(timer)
      window.removeEventListener('keydown', onCapsLock)
    }
  }, [monitoringMouse])
  useEffect(() => {
    if (!notice || notice.error) return
    const timer = window.setTimeout(() => setNotice(undefined), 4500)
    return () => window.clearTimeout(timer)
  }, [notice])

  if (!settings) return <main className="startup"><span className="brand-icon" aria-hidden="true">69</span>
    <h1>SixNine NoReoil</h1>
    {startupError ? <><p role="alert">{startupError}</p><button className="button primary" onClick={() => location.reload()}>Reintentar</button></>
      : <p role="status">Abriendo la biblioteca local…</p>}
  </main>
  const options = profiles.filter(p => p.variant === variant.id)
  const peers = weapon.variants.flatMap(v => {
    const candidates = profiles.filter(item => item.variant === v.id && item.calibration)
    const peer = candidates.find(p => p.id === selected[v.id]) ?? candidates[0]
    return peer ? [peer] : []
  })
  const saved = options.find(p => p.id === selected[variant.id]) ?? options[0]
  const draftKey = (id: number) => variant.id + '/' + id
  const chosen = selected[variant.id] === 0 ? 0 : (saved?.id ?? 0)
  const profile = drafts[draftKey(chosen)] ?? (chosen && saved ? saved : newProfile(variant, settings))
  const activeWeapon = mouse ? catalog.find(item => item.variants.some(v => v.id === mouse.variant)) : undefined
  const activeVariant = activeWeapon?.variants.find(v => v.id === mouse?.variant)
  const runningSelected = mouse?.profileId === profile.id && mouse.phase !== 'blocked'
  const canTest = variant.automatic && (profile.initialCounts !== null ||
    (!!profile.calibration && matchesDevice(settings, profile.calibratedWith)))
  const dirty = !profile.id || JSON.stringify(profile) !== JSON.stringify(saved)
  const applying = runningSelected && dirty
  const canDeactivate = runningSelected && !applying
  const activationLabel = applying ? (mouse.phase === 'paused' ? 'Aplicar y reanudar' : 'Aplicar cambios')
    : (canDeactivate ? 'Desactivar ' : 'Activar ') + weapon.name + ' ' + markLabel(variant)
  const cleanQuery = query.trim().toLocaleLowerCase('es')
  const visible = catalog.filter(item => [item.name, item.model, item.category, ...item.aliases,
    item.variants.some(version => version.police) ? 'Policía Policia' : '',
    item.id === 'kl-545' ? 'AK47 AK-47' : ''].join(' ').toLocaleLowerCase('es').includes(cleanQuery))
  const report = (text: string, error = false) => setNotice({ text, error })

  function chooseWeapon(next: Weapon, mark?: number) {
    setWeapon(next)
    setVariant(next.variants.find(item => item.mark === mark) ?? next.variants[0])
    if (page === 'settings') setPage('catalog')
  }

  function chooseProfile(id: number) {
    setSelected(previous => ({ ...previous, [variant.id]: id }))
  }

  function updateProfile(value: Profile) {
    setDrafts(previous => ({ ...previous, [draftKey(value.id)]: value }))
  }

  function clearDraft(id: number) {
    setDrafts(previous => {
      const copy = { ...previous }
      delete copy[draftKey(id)]
      return copy
    })
  }

  function receiveProfile(value: Profile) {
    setProfiles(previous => previous.some(item => item.id === value.id)
      ? previous.map(item => item.id === value.id ? value : item) : [...previous, value])
    setSelected(previous => ({ ...previous, [value.variant]: value.id }))
  }

  function startProfile() {
    if (!settings) return
    updateProfile(newProfile(variant, settings))
    chooseProfile(0)
    setPage('catalog')
  }

  async function perform(action: () => Promise<void>) {
    setBusy(true)
    try { await action() }
    catch (error) { report(errorText(error), true) }
    finally { setBusy(false) }
  }

  function activateMouse() {
    void perform(async () => {
      const { status, profile: stored } = await api.activateMouse(profile)
      clearDraft(profile.id)
      receiveProfile(stored)
      mouseRevision.current++
      setMouse(status)
    })
  }

  function deactivateMouse() {
    void perform(async () => {
      await api.stopMouse()
      mouseRevision.current++
      setMouse(null)
    })
  }

  function testMouse() {
    void perform(async () => {
      const plan = await api.previewMouse(profile)
      setMouseTest({ plan, label: weapon.name + ' ' + markLabel(variant) + ' · ' + profile.name })
    })
  }

  function persist(value: Profile, message: string, clear = true) {
    void perform(async () => {
      const returned = await api.saveProfile(value)
      if (clear) clearDraft(value.id)
      receiveProfile(returned)
      report(message)
    })
  }

  function importFile() {
    void perform(async () => {
      const imported = await api.importProfile()
      if (!imported) return
      const target = catalog.find(item => item.variants.some(version => version.id === imported.variant))
      if (target) chooseWeapon(target, target.variants.find(version => version.id === imported.variant)?.mark)
      receiveProfile(imported)
      setPage('catalog')
      report('Perfil importado.')
    })
  }

  function deleteProfile() {
    if (!confirm) return
    const toDelete = confirm
    setConfirm(undefined)
    void perform(async () => {
      await api.removeProfile(toDelete.id)
      setProfiles(previous => previous.filter(item => item.id !== toDelete.id))
      setDrafts(previous => {
        const next = { ...previous }
        delete next[draftKey(toDelete.id)]
        return next
      })
      report('Perfil eliminado.')
    })
  }

  return <div className="app-shell">
    <aside className="sidebar">
      <div className="brand"><span className="brand-icon" aria-hidden="true">69</span>
        <div><strong>SixNine</strong><span>NoReoil</span></div></div>
      <div className="catalog-head"><h2>Armas</h2><small>{catalog.length}</small></div>
      <label className="search"><Search size={15} /><input aria-label="Buscar arma" placeholder="Buscar arma" value={query}
        onChange={event => setQuery(event.currentTarget.value)} /></label>
      <div className="weapon-list" aria-label="Familias de armas">
        {visible.map(item => <button key={item.id} className={'weapon-row ' + (item.id === weapon.id ? 'active' : '')}
          aria-pressed={item.id === weapon.id} onClick={() => chooseWeapon(item)}>
          <span className="weapon-thumb"><img src={item.image} alt="" /></span>
          <span><strong>{item.name}</strong><small>{item.model ?? item.category}</small></span>
          {item.id === weapon.id && <ChevronRight className="weapon-chevron" size={16} />}
        </button>)}
        {!visible.length && <span className="no-results">No hay armas con ese nombre.</span>}
      </div>
      <div className="sidebar-bottom">
        <div className="device"><Mouse size={19} /><div><strong>{settings.mouse}</strong>
          <small>{fmt(settings.dpi)} DPI <b>·</b> {fmt(settings.pollingHz)} Hz</small></div></div>
        <div className="local"><HardDrive size={13} /><span>Datos locales</span><small>v1.3.0</small></div>
      </div>
    </aside>
    <main className="workspace">
      <nav className="topbar" aria-label="Secciones">
        {pages.map(({ id, name, icon: Icon }) => <button key={id} className={'top-tab ' + (page === id ? 'active' : '')}
          aria-current={page === id ? 'page' : undefined} onClick={() => setPage(id)}><Icon size={16} />{name}</button>)}
      </nav>
      <div className="content">
        {mouse && <div className="mouse-status">
          <div role="status">
            <Tag tone={mouse.phase === 'active' ? 'good' : 'pending'}>
              {mouse.phase === 'active' ? 'Activo' : mouse.phase === 'paused' ? 'En pausa' : 'Windows bloqueó la entrada'}
            </Tag>
            <strong>{activeWeapon && activeVariant ? activeWeapon.name + ' ' + markLabel(activeVariant) : mouse.variant}</strong>
            <span>{mouse.profileName}</span>
            {mouse.initial && <Tag tone="estimate">Ajuste inicial</Tag>}
          </div>
          <div>
            {mouse.phase !== 'blocked' && <small>Solo en ROB RUN · Ambos clics · Bloq Mayús</small>}
            {mouse.phase !== 'blocked' && <button className="button secondary" disabled={busy}
              onClick={() => void perform(async () => api.toggleMouse())}>
              {mouse.phase === 'active' ? 'Pausar' : 'Reanudar'}
            </button>}
            <button className="button secondary" onClick={deactivateMouse} disabled={busy}>
              <Power size={14} />Desactivar
            </button>
          </div>
        </div>}
        {page !== 'settings' && <div className="toolbar">
          <div className="version-picker" role="group" aria-label="Versión del arma">
            <strong>Versión</strong>
            <div>{weapon.variants.map(mark => <button key={mark.id}
              className={mark.id === variant.id ? 'active' : ''} aria-pressed={mark.id === variant.id}
              onClick={() => setVariant(mark)}>{markLabel(mark)}</button>)}</div>
          </div>
          {page === 'catalog' && <div className="toolbar-actions">
            <button className={'button ' + (canDeactivate ? 'secondary' : 'primary')}
              onClick={canDeactivate ? deactivateMouse : activateMouse} disabled={busy || (!canDeactivate && !canTest)}>
              {applying ? <Save size={15} /> : canDeactivate ? <Power size={15} /> : <Mouse size={15} />}
              {activationLabel}
            </button>
            <button className="button secondary" onClick={testMouse} disabled={busy || !canTest}>Probar clics</button>
            <button className="button secondary" onClick={importFile} disabled={busy}><ArrowUpToLine size={15} />Importar</button>
            <button className="button secondary" onClick={startProfile} disabled={busy}><Plus size={17} />Nuevo perfil</button>
          </div>}
        </div>}
        {page === 'catalog' && <Overview weapon={weapon} variant={variant} settings={settings} profile={profile}
          profiles={options} choose={chooseProfile} change={updateProfile} busy={busy} dirty={dirty}
          save={() => persist(profile, 'Perfil guardado.')}
          simulate={() => setPage('simulator')}
          copySource={() => navigator.clipboard.writeText(weapon.source).then(() => report('Enlace de la fuente copiado.'),
            () => report('No se pudo acceder al portapapeles.', true))}
          duplicate={() => persist({ ...profile, id: 0, name: [...profile.name].slice(0, 72).join('') + ' (copia)' }, 'Perfil duplicado.', false)}
          exportFile={() => void perform(async () => { if (await api.exportProfile(profile)) report('Perfil exportado.') })}
          remove={() => setConfirm(profile)} />}
        {page === 'simulator' && <Simulator key={variant.id + '/' + profile.id} weapon={weapon} variant={variant}
          settings={settings} profile={profile} busy={busy} peers={peers} save={value => persist(value, 'Calibración guardada.')} />}
        {page === 'lua' && <Script key={variant.id + '/' + profile.id} settings={settings} profile={profile}
          profiles={options} choose={chooseProfile} report={report} calibrate={() => setPage('simulator')} automatic={variant.automatic} />}
        {page === 'settings' && <SettingsPage settings={settings} busy={busy}
          save={value => void perform(async () => { setSettings(await api.saveSettings(value)); report('Ajustes guardados.') })} />}
      </div>
    </main>
    {notice && <div className={'toast ' + (notice.error ? 'error' : '')} role={notice.error ? 'alert' : 'status'}>
      {notice.error ? <AlertCircle size={18} /> : <CheckCircle2 size={18} />}
      <span>{notice.text}</span><button className="icon-button" aria-label="Cerrar mensaje" onClick={() => setNotice(undefined)}><X size={16} /></button>
    </div>}
    {mouseTest && <MouseTest {...mouseTest} close={() => setMouseTest(undefined)} />}
    {confirm && <Modal title="Eliminar perfil" close={() => setConfirm(undefined)}>
      <p>Se eliminará «{confirm.name}» de esta versión.</p>
      <div className="dialog-actions"><button autoFocus className="button secondary" onClick={() => setConfirm(undefined)}>Cancelar</button>
        <button className="button delete" onClick={deleteProfile}>Eliminar</button></div>
    </Modal>}
  </div>
}

createRoot(document.getElementById('root')!).render(<App />)
