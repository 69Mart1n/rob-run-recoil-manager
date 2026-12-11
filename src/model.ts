import { invoke } from '@tauri-apps/api/core'
import data from './catalog.json'

export type Point = [number, number]
export type Calibration = { kind: 'scaled'; x: number; y: number } | { kind: 'manual'; deltas: Point[] }

export interface Settings {
  mouse: string
  dpi: number
  pollingHz: number
  sensitivity: number
  ads: number
  intervalMs: number
}
export interface Profile {
  id: number
  name: string
  variant: string
  intensity: number
  intervalMs: number
  initialCounts: number | null
  continuous: boolean
  calibration: Calibration | null
  calibratedWith: Settings | null
}
export interface Variant {
  id: string
  mark: number
  rpm: number
  magazine: number
  shotMs: number
  accuracy: { firstCm: number; maxCm: number } | null
  pattern: Point[] | null
  initialCounts: number | null
  automatic: boolean
  availability: 'listed_live' | 'unconfirmed'
  police: string | null
}
export interface Weapon {
  id: string
  name: string
  model: string | null
  category: string
  aliases: string[]
  image: string
  source: string
  variants: [Variant, ...Variant[]]
}
export type Trigger = 'mouse4' | 'mouse5' | 'scrollLock' | 'capsLock' | 'numLock'
export interface Options {
  trigger: Trigger
  requireAds: boolean
}
interface Snapshot { settings: Settings; profiles: Profile[] }
export interface MouseStatus {
  profileId: number
  profileName: string
  variant: string
  phase: 'active' | 'paused' | 'blocked'
  initial: boolean
}
export interface MousePlan {
  steps: { ms: number; dx: number; dy: number }[]
  continuous: { intervalMs: number; dyHundredths: number } | null
  initial: boolean
}

export const catalog = data as Weapon[]
export const defaultOptions: Options = { trigger: 'scrollLock', requireAds: false }

export const api = {
  snapshot: () => invoke<Snapshot>('snapshot'),
  saveProfile: (profile: Profile) => invoke<Profile>('save_profile', { profile }),
  removeProfile: (id: number) => invoke<void>('remove_profile', { id }),
  saveSettings: (settings: Settings) => invoke<Settings>('save_settings', { settings }),
  activateMouse: (profile: Profile) => invoke<{ status: MouseStatus; profile: Profile }>('activate_mouse', { profile }),
  previewMouse: (profile: Profile) => invoke<MousePlan>('preview_mouse', { profile }),
  mouseStatus: () => invoke<MouseStatus | null>('mouse_status'),
  toggleMouse: () => invoke<void>('toggle_mouse'),
  stopMouse: () => invoke<void>('stop_mouse'),
  previewLua: (profile: Profile, options: Options) => invoke<string>('preview_lua', { profile, options }),
  exportLua: (profile: Profile, options: Options) => invoke<boolean>('export_lua', { profile, options }),
  exportProfile: (profile: Profile) => invoke<boolean>('export_profile', { profile }),
  importProfile: () => invoke<Profile | null>('import_profile'),
}

export const fmt = (value: number, digits = 2) =>
  value.toLocaleString('es-UY', { maximumFractionDigits: digits })
export const markLabel = (variant: Variant) => 'MK' + variant.mark

export function newProfile(variant: Variant, settings: Settings): Profile {
  return { id: 0, name: 'Nuevo perfil', variant: variant.id, intensity: 100,
    intervalMs: settings.intervalMs, initialCounts: variant.initialCounts, continuous: true, calibration: null, calibratedWith: null }
}

export function matchesDevice(settings: Settings, saved: Settings | null) {
  return Boolean(saved && settings.mouse === saved.mouse && settings.dpi === saved.dpi
    && settings.pollingHz === saved.pollingHz && settings.sensitivity === saved.sensitivity
    && settings.ads === saved.ads)
}

export function cumulative(deltas: Point[]): Point[] {
  let x = 0, y = 0
  return [[0, 0], ...deltas.map(([dx, dy]): Point => [x += dx, y += dy])]
}

export function counts(variant: Variant, calibration: Calibration | null): Point[] | null {
  if (!calibration) return null
  if (calibration.kind === 'manual') return calibration.deltas
  const { x, y } = calibration
  return variant.pattern?.map(([dx, dy]) => [dx * x, dy * y]) ?? null
}

export function parseManual(raw: string, max: number): Point[] {
  const lines = raw.trim().split(/\r?\n/).filter(line => line.trim())
  if (!lines.length || lines.length > max) throw new Error('Ingresá entre 1 y ' + max + ' filas.')
  return lines.map((line, i) => {
    const cells = line.trim().split(/[;\t ]+/)
    const value = cells.map(cell => /^[+-]?(?:\d+(?:[.,]\d+)?|[.,]\d+)$/.test(cell) ? Number(cell.replace(',', '.')) : NaN)
    const [x, y] = value
    if (cells.length !== 2 || x === undefined || y === undefined
      || !Number.isFinite(x) || !Number.isFinite(y) || Math.abs(x) > 10_000 || Math.abs(y) > 10_000) {
      throw new Error('La fila ' + (i + 1) + ' debe tener dos valores finitos de hasta 10.000 cuentas, separados por espacio o punto y coma.')
    }
    return [x, y]
  })
}

export function errorText(error: unknown) {
  return error instanceof Error ? error.message : String(error)
}
