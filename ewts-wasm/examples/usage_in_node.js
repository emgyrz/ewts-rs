const fs = require('fs')
const path = require('path')

const {ewtsToUnicode} = require('ewts/nodejs')

fs.promises.readFile(path.resolve(__dirname, './example_ewts_txt.txt'))
  .then((src) => {
    const ewtsText = src.toString()
    const {unicode: tibetanText, warnings} = ewtsToUnicode(ewtsText)

    console.log('Input text is:\n', ewtsText)
    console.log('And converted is:\n', tibetanText)
    console.log('Warnings:', warnings)
  })

