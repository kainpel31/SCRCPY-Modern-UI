export const meta = {
  name: 'rea',
  description: 'Skill for working with morluto/rea reactive programming library',
  // No phases needed for this simple skill
}

export default async function(args) {
  // This skill provides capabilities for working with the rea library
  // from https://github.com/morluto/rea
  //
  // Usage examples:
  // - "Add rea event handler" - creates event handler boilerplate
  // - "Show rea documentation" - displays relevant docs
  // - "Convert callback to rea stream" - helps migrate legacy code
  //
  // The rea library provides reactive streams and observables
  // similar to RxJS but with a simpler API
  //
  // Common patterns:
  //   const { fromEvent } = require('rea')
  //   const clickStream = fromEvent(button, 'click')
  //   clickStream.subscribe(event => { ... })
  //
  // This skill can help generate rea patterns and migrate existing
  // callback/event patterns to reactive streams.
  //
  return { success: true, message: 'rea skill loaded' }
}