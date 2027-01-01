import { createHash } from 'node:crypto'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const root = new URL('../', import.meta.url)
const lockPath = fileURLToPath(new URL('src/design/CHECKSUM', root))

export const designFiles = [
  ...readdirSync(new URL('src/design/', root)).filter(name => name.endsWith('.css')).sort().map(name => `src/design/${name}`),
  'src/components/AppIcon.vue',
  'src/components/ui/AppSelect.vue',
  'src/components/ui/AppSwitch.vue',
  'src/components/ui/AppTooltip.vue',
  'docs/design.md',
]

export function designChecksum() {
  const hash = createHash('sha256')
  for (const file of designFiles) hash.update(`${file}\n`).update(readFileSync(new URL(file, root), 'utf8').replaceAll('\r\n', '\n')).update('\n')
  return hash.digest('hex')
}

export function recordedChecksum() {
  return readFileSync(lockPath, 'utf8').trim()
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const checksum = designChecksum()
  if (process.argv.includes('--write')) writeFileSync(lockPath, `${checksum}\n`)
  console.log(checksum)
}
