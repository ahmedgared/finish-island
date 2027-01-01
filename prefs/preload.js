const { contextBridge, ipcRenderer } = require('electron');

const on = (channel) => (cb) => ipcRenderer.on(channel, (_e, data) => cb(data));

contextBridge.exposeInMainWorld('prefs', {
  features: () => ipcRenderer.invoke('features-get'),
  setFeatures: (patch) => ipcRenderer.send('features-set', patch),
  resetFeatures: () => ipcRenderer.send('features-reset'),
  onFeatures: on('features'),
  // (3.3.26) a theme the user wrote, from a file
  themeImport: () => ipcRenderer.invoke('theme-import'),
  acctCall: (req) => ipcRenderer.invoke('acct-call', req),
  netDiag: () => ipcRenderer.invoke('net-diag'),
  taskbarTheme: (req) => ipcRenderer.invoke('taskbar-theme', req),
  notifAccess: (ask) => ipcRenderer.invoke('notif-access', { ask: !!ask }),
  themeClear: () => ipcRenderer.invoke('theme-clear'),
  general: () => ipcRenderer.invoke('general-get'),
  setGeneral: (key, value) => ipcRenderer.send('general-set', key, value),
  onGeneral: on('general'),
  window: (action) => ipcRenderer.send('prefs-window', action),
  previewReminder: () => ipcRenderer.send('reminder-preview'),
  bridgeStatus: () => ipcRenderer.invoke('bridge-status'),
  openLog: () => ipcRenderer.send('open-log'),
  copyReport: () => ipcRenderer.invoke('copy-report'),
  location: () => ipcRenderer.invoke('loc-get'),
  searchCity: (q) => ipcRenderer.invoke('loc-search', q),
  setLocation: (loc) => ipcRenderer.send('loc-set', loc),
  onLocation: on('location'),
  calendar: () => ipcRenderer.invoke('cal-get'),
  setCalendar: (url) => ipcRenderer.invoke('cal-set', url),
  onCalendar: on('calendar'),
  openSupport: (key) => ipcRenderer.send('open-support', key),
  // (3.3.83) the subscription page, opened from the Pro screen
  openUrl: (u) => ipcRenderer.send('open-url', u),
  downloadFolders: () => ipcRenderer.invoke('dl-folders'),
  addDownloadFolder: () => ipcRenderer.invoke('dl-folder-add'),
  removeDownloadFolder: (p) => ipcRenderer.invoke('dl-folder-remove', p),
  plugins: () => ipcRenderer.invoke('plugins-list'),
  // (3.3.95) a plugin from a file: what it declares, then the user's yes
  pluginInstallYes: (file) => ipcRenderer.invoke('plugin-install-yes', { file }),
  onPlugins: on('plugins-list'),
  onPluginProgress: on('plugin-progress'),
  installPlugin: (id) => ipcRenderer.invoke('plugin-install', id),
  installPluginFile: () => ipcRenderer.invoke('plugin-install-file'),
  removePlugin: (id) => ipcRenderer.send('plugin-remove', id),
  enablePlugin: (id, on) => ipcRenderer.send('plugin-enable', id, on),
  pluginSet: (id, key, value) => ipcRenderer.send('plugin-setting', id, key, value),
  onShowPage: on('show-page'),
  // (3.6.67) Settings › الماتشات: the followed team, leagues and alerts
  matches: () => ipcRenderer.invoke('matches-get'),
  setMatches: (patch) => ipcRenderer.invoke('matches-set', patch),
  searchTeam: (q) => ipcRenderer.invoke('team-search', q),
  matchPictures: (leagues, ids) => ipcRenderer.invoke('match-pictures', { leagues, ids }),
});
