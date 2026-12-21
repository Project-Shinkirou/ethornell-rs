async () => {
  const read = async name => new Uint8Array(await (await fetch(name)).arrayBuffer())
  const core = {
    glue: await read('bindings.js'),
    wasm: await read('shinki_emu_core.wasm'),
    adapter: await read('adapter.js'),
    font: await read('font.ttf'),
  }
  const saves = new Map()
  async function run(name, negative) {
    const file = new File([await read(name)], 'system.arc')
    const worker = new Worker('./worker.js', {type: 'module'})
    const canvas = new OffscreenCanvas(320, 240)
    const events = []
    let timer, started = false, closing = false, saved = false
    try {
      return await new Promise((resolve, reject) => {
        const fail = reason => reject(Error(name + ': ' + reason + ' ' + events))
        timer = setTimeout(() => fail('timeout'), 30000)
        worker.onerror = e => fail(e.message)
        worker.onmessage = ({data}) => {
          events.push(data.type)
          switch (data.type) {
            case 'error':
            case 'dialog':
            case 'confirm':
              return fail(data.message || data.type)
            case 'started':
              started = true
              worker.postMessage({type: 'input', kind: 1, x: 4, y: 5, code: 0, value: 0})
              worker.postMessage({type: 'snapshot'})
              break
            case 'persist':
              if (data.path !== 'BGI.gdb' || !data.bytes?.length) return fail('save')
              saves.set(data.path, data.bytes)
              saved = true
              break
            case 'surface':
              if (!started || data.size !== 320 * 240 * 4) return fail('surface')
              if (closing && negative) return resolve(events)
              if (!closing && (negative || saved)) {
                closing = true
                worker.postMessage({type: 'close'})
              }
              if (negative || !closing) worker.postMessage({type: 'snapshot'})
              break
            case 'closed':
              if (negative || !closing || !saved) return fail('unexpected close')
              resolve(events)
          }
        }
        worker.postMessage({
          ...core, type: 'start', canvas, display: {passes: [], period: 0},
          files: [file], paths: [file.name], saves: [...saves],
          width: 320, height: 240, settings: {silent: true},
        }, [canvas])
      })
    } finally {
      clearTimeout(timer)
      worker.terminate()
    }
  }
  const probe = await run('probe.arc', true)
  const first = await run('lifecycle.arc', false)
  const second = await run('lifecycle.arc', false)
  return {probe, first, second, bytes: saves.get('BGI.gdb').length}
}
