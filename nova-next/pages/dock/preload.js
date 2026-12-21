// (3.4.0) The dock's bridge (preload). The page needs three things: the app's data (the app list,
// the prayer times, the weather, the network), a way to act on it (launch, reorder), and its own
// three messages (hide, ready, state). Everything else goes through the app's usual channels, so
// the dock reads the same answers the island does.
const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('dock', {
  call: (channel, ...args) => ipcRenderer.invoke(channel, ...args),
  tell: (channel, ...args) => ipcRenderer.send(channel, ...args),
  on: (channel, cb) => ipcRenderer.on(channel, (_e, data) => cb(data)),
  setFeatures: (patch) => ipcRenderer.send('features-set', patch),
});
