import { Crosshair } from 'lucide-react'
import { cumulative, fmt, type Point } from './model'

export interface Series {
  name: string
  color: string
  deltas: Point[]
  dashed?: boolean
}

const width = 590
const height = 294
const pad = 31

export function Chart({ series, limit, unit }: { series: Series[]; limit?: number; unit: string }) {
  if (!series.length) return <div className="chart-empty"><Crosshair size={34} strokeWidth={1.3} />
    <strong>Patrón pendiente</strong><span>Guardá una muestra manual para dibujar la trayectoria.</span></div>

  const lines = series.map(item => ({ ...item, points: cumulative(item.deltas) }))
  const all = lines.flatMap(item => item.points)
  const xValues = all.map(([x]) => x), yValues = all.map(([, y]) => y)
  const minX = Math.min(...xValues), maxX = Math.max(...xValues)
  const minY = Math.min(...yValues), maxY = Math.max(...yValues)
  const centerX = (minX + maxX) / 2, centerY = (minY + maxY) / 2
  const scale = Math.min((width - 2 * pad) / Math.max(1, maxX - minX),
    (height - 2 * pad) / Math.max(1, maxY - minY))
  const x = (p: number) => width / 2 + (p - centerX) * scale
  const y = (p: number) => height / 2 + (p - centerY) * scale
  const grid = Array.from({ length: 13 }, (_, i) => i)

  return <div className="chart">
    <div className="chart-frame">
      <svg viewBox={'0 0 ' + width + ' ' + height} role="img" aria-label={'Trayectorias de retroceso en ' + unit}>
        {grid.map(i => <line key={'x'+i} className="grid-line" x1={i * width / 12} x2={i * width / 12} y1={0} y2={height} />)}
        {grid.slice(0, 7).map(i => <line key={'y'+i} className="grid-line" x1={0} x2={width} y1={i * height / 6} y2={i * height / 6} />)}
        <line className="zero-line" x1={x(0)} x2={x(0)} y1={0} y2={height} />
        <line className="zero-line" x1={0} x2={width} y1={y(0)} y2={y(0)} />
        {lines.map(line => {
          const points = line.points.slice(0, limit ?? line.points.length)
          return <g key={line.name} stroke={line.color}>
            <polyline fill="none" strokeWidth="2" strokeDasharray={line.dashed ? '5 4' : undefined}
              points={points.map(([px, py]) => x(px) + ',' + y(py)).join(' ')} />
            {points.slice(1).map(([px, py], i) => <circle key={i} cx={x(px)} cy={y(py)}
              r={i === points.length - 2 ? 3.6 : 2.1} strokeWidth="0" fill={line.color} />)}
          </g>
        })}
        <circle cx={x(0)} cy={y(0)} r="6" fill="#191919" stroke="#a4a4a4" />
        <path d={'M ' + (x(0) - 9) + ' ' + y(0) + ' h 18 M ' + x(0) + ' ' + (y(0) - 9) + ' v 18'}
          stroke="#a4a4a4" strokeWidth="1" />
        <text x="14" y="21" className="axis-label">Y · {unit}</text>
        <text x={width - 15} y={height - 13} textAnchor="end" className="axis-label">X · {unit}</text>
        {all.length > 1 && <text x="14" y="40" className="axis-label">ΔY {fmt(minY)} a {fmt(maxY)}</text>}
      </svg>
    </div>
    <div className="legend">{series.map(item => <span key={item.name}><i style={{ backgroundColor: item.color }} />{item.name}</span>)}</div>
  </div>
}
