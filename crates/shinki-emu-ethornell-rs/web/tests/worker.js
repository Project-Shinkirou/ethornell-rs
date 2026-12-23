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
    const audio = name === 'tone.arc' ? new MessageChannel() : null
    let heard = false
    let timer, started = false, closing = false, saved = false
    try {
      return await new Promise((resolve, reject) => {
        const fail = reason => reject(Error(name + ': ' + reason + ' ' + events))
        timer = setTimeout(() => fail('timeout'), 30000)
        worker.onerror = e => fail(e.message)
        // Drain stereo PCM without opening a device. Both Manager 0.6 and
        // 0.7 accept a frame count and return transferable float samples.
        if (audio) audio.port1.onmessage = ({data}) => {
          const chunk = data.chunk ?? data
          if (chunk.length !== 4096 || !chunk.every(Number.isFinite)) return fail('PCM')
          if (chunk.some(v => Math.abs(v) > 0.001)) {
            heard = true
            events.push('PCM')
          } else if (!closing) setTimeout(() => audio.port1.postMessage(2048), 40)
        }
        worker.onmessage = ({data}) => {
          events.push(data.type)
          switch (data.type) {
            case 'error':
            case 'dialog':
            case 'confirm':
              return fail(data.message || data.type)
            case 'started':
              started = true
              audio?.port1.postMessage(2048)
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
              if (!closing && (negative || (saved && (!audio || heard)))) {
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
          width: 320, height: 240, settings: {silent: !audio},
          sampleRate: 48000, audioPort: audio?.port2,
        }, audio ? [canvas, audio.port2] : [canvas])
      })
    } finally {
      clearTimeout(timer)
      audio?.port1.close()
      worker.terminate()
    }
  }
  const probe = await run('probe.arc', true)
  const first = await run('lifecycle.arc', false)
  const second = await run('lifecycle.arc', false)
  const tone = await run('tone.arc', false)
  return {probe, first, second, tone, bytes: saves.get('BGI.gdb').length}
}
