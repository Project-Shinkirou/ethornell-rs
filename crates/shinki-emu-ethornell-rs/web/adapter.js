// SPDX-License-Identifier: MPL-2.0
// Browser-only binding of upstream ethornell_vm::web to CoreKit host services.
export async function open(module, query, host) {
  const { files, paths, saves, font, settings, canvas, width, height, sampleRate } = host
  globalThis.ethornellReadAt = host.readAt
  globalThis.ethornellSaveUserFile = host.write
  globalThis.ethornellRemoveUserFile = host.remove
  globalThis.shinkiReadSurface = host.readSurface
  module.setAudioSampleRate(sampleRate || 48000)
  const listing = paths.map((path, i) => [path, files[i].size])
  const session = new module.CoreKitSession(query, listing, saves, new Uint8Array(font),
    !!settings.gbk, !!settings.silent, true, width, height)
  try {
    session.attach(await module.createRenderer(canvas, width, height, session.font()))
    return session
  } catch (error) {
    session.free()
    throw error
  }
}
