import { readFile } from 'node:fs/promises'
import { ewtsToUnicode } from 'ewts'

const ewtsText = await readFile(new URL('./example_ewts_txt.txt', import.meta.url), 'utf8')
const { unicode: tibetanText, warnings } = ewtsToUnicode(ewtsText)

console.log('Input text is:\n', ewtsText)
console.log('And converted is:\n', tibetanText)
console.log('Warnings:', warnings)
