#!/usr/bin/env node

const fs = require('fs')
const path = require('path');


const pckgs = ['.', 'nodejs', 'web']
  .map(dir => {
    const pckg = require(pckgPath(dir));

    renameMainFilesAsIndex(pckg)

    // wasm-pack leaves the `inline_js` snippets out of "files"
    if (fs.existsSync(path.join(__dirname, './pkg', dir, 'snippets'))) {
      pckg.files.push('snippets/')
    }
    
    return { dir, pckg }
  })

pckgs.slice(1).forEach(({dir, pckg}) => {
  pckg.files.forEach(f => {
    pckgs[0].pckg.files.push(dir + '/' + f)
  })
  pckgs[0].pckg.files.push(dir + '/package.json')
})

// npm adds "LICENSE" files by itself, but not "LICENSE-MIT" and the like.
fs.readdirSync(path.join(__dirname, './pkg'))
  .filter(f => f.startsWith('LICENSE'))
  .forEach(f => pckgs[0].pckg.files.push(f))

pckgs.forEach(({dir, pckg}) => {
  fs.writeFileSync(pckgPath(dir), JSON.stringify(pckg, null, 2))
})

function pckgPath(dir) {
  return path.join(__dirname, './pkg', dir, 'package.json')
}

function renameMainFilesAsIndex(pckg) {
  pckg.name = 'ewts'
  pckg.files = renameFilesInArr(pckg.files)

  pckg.main = "index.js"
  pckg.types = "index.d.ts"

  // The form `npm publish` expects; otherwise it warns and fixes it itself.
  if (pckg.repository) {
    pckg.repository.url = 'git+' + pckg.repository.url.replace(/^git\+/, '').replace(/(\.git)?$/, '.git')
  }

  if (pckg.sideEffects) {
    pckg.sideEffects = renameFilesInArr(pckg.sideEffects)
  }

  function renameFilesInArr(arr) {
    return arr.map(fName => {
      if (fName.match(/((ewts_wasm\.js)|(ewts_wasm\.d\.ts))$/)) {
        return fName.replace('ewts_wasm', 'index')
      }
      return fName
    })
  }
}
