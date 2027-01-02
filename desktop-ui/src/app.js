'use strict';

const $ = id => document.getElementById(id);
const messages = {
  id: {
    stopped: 'Belum terhubung', starting: 'Menyiapkan koneksi…', running: 'Aktif', stopping: 'Menghentikan…', error: 'Belum terhubung',
    theme: 'Tema', systemTheme: 'Sistem', lightTheme: 'Terang', darkTheme: 'Gelap', language: 'Bahasa',
    code: 'Tampilkan kode', network: 'Main di HP', import: 'Impor pengaturan',
    lan: 'Gunakan jaringan rumah yang sama. PC boleh pakai kabel LAN dan HP pakai Wi-Fi. Masuk ke Cloud Save di Arisa32, lalu gunakan akun Google yang sama di PC.',
    pc: 'Jaringan PC', phone: 'Batasi ke IP HP tertentu (opsional)', desktop: 'JSON Desktop (opsional)',
    auto: 'Otomatis', advanced: 'Pengaturan lanjutan', developer: 'Konfigurasi Google untuk pengembang',
    googleHelp: 'Kosongkan kolom ini untuk memakai konfigurasi login bawaan. Pilihan file JSON hanya untuk pengembang.',
    available: 'Jaringan terdeteksi', offline: 'Sambungkan PC ke Wi-Fi atau kabel jaringan rumah.', retry: 'Periksa jaringan lagi',
    waiting: 'Pindai QR di HP', scan: 'Di Arisa32, pilih Tambah game, Main dari PC, lalu Pindai QR atau Ketik kode.\n\nArisa32 memakai akun Cloud Save. Jangan bagikan kode ini.',
    renew: 'Kode baru', expires: 'Kode berlaku selama', authorizing: 'Memeriksa akun Cloud Save…',
    authorizeHelp: 'Biarkan Arisa32 terbuka di HP. Jika Anda membatalkan koneksi, buat kode baru.',
    connected: 'HP terhubung', chooseGame: 'Buka Daftar Game di HP dan pilih game bertanda Remote Play. Anda bisa berganti game tanpa memindai ulang QR.',
    playing: 'Sedang dimainkan di HP', playingHelp: 'Biarkan PC menyala. Tutup game di HP sebelum membuka atau mengubah berkasnya di PC. Simpanan ada di HP.',
    preparing: 'Menyiapkan game di HP', preparingHelp: 'Bridge sedang memeriksa dan meminjam berkas game. Biarkan kedua aplikasi terbuka sampai game siap.',
    inUse: 'Sedang dipakai di HP. Tutup game di HP untuk mengubah profil atau menghapusnya dari daftar.',
    ended: 'Tidak ada koneksi aktif', endedHelp: 'Kode sudah tidak berlaku. Buat kode baru untuk menghubungkan HP.',
    confirm: 'Mengakhiri koneksi akan menutup game di HP. Simpan permainan di HP terlebih dahulu.', disconnect: 'Akhiri koneksi',
    games: 'Game di PC', add: 'Tambah game', browse: 'Pilih file', profile: 'Profil game', choose: 'Pilih judul…',
    manage: 'Kelola game', applyGames: 'Terapkan perubahan', updated: 'Daftar game diperbarui.',
    editHelp: 'Game yang sedang dipakai di HP tetap terkunci dalam daftar. Game lain bisa ditambah atau dihapus. Menghapus dari daftar tidak menghapus berkas game atau simpanan.',
    noShared: 'Belum ada game yang dibagikan. Pilih Kelola game untuk menambahkannya.',
    empty: 'Pilih file EXE utama game. Folder AdvData harus berada di samping file tersebut.',
    remove: 'Hapus dari daftar', quit: 'Keluar', check: 'Periksa game', save: 'Simpan', start: 'Masuk dengan Google', stop: 'Hentikan', cancel: 'Batalkan',
    saved: 'Pengaturan tersimpan di PC ini.', checking: 'Memeriksa file game…', assets: 'aset',
    tray: 'Saat jendela ditutup atau dikecilkan, Bridge tetap berjalan. Buka lagi lewat ikon di baki sistem atau jalankan aplikasi lagi.',
    noTray: 'Baki sistem tidak tersedia. Kecilkan jendela agar Bridge tetap berjalan.',
    unix: 'Selama bermain, jangan jalankan atau ubah game di komputer ini. Aplikasi lain bisa mengabaikan kunci file.',
    unavailable: 'Buka Arisa32 Bridge lewat aplikasi desktop.', needGames: 'Tambahkan setidaknya satu game.',
    needProfile: 'Pilih profil untuk setiap game.', duplicate: 'Game ini sudah ada dalam daftar.',
    profileUnavailable: 'Remote Play belum tersedia untuk {name}. Profil Android dan format save PC-nya belum diverifikasi. Entri lama tetap tersimpan. Hapus dari daftar berbagi untuk melanjutkan.',
    remoteUnavailable: 'Remote Play belum tersedia',
    badAddress: 'Periksa jaringan PC atau kosongkan batas IP HP untuk memakai deteksi otomatis.',
    missingOAuth: 'Periksa konfigurasi Google untuk Arisa32 Bridge di PC ini.',
    badDesktop: 'Pilih file JSON klien Desktop Arisa32 Bridge yang sesuai.',
    unconfiguredGoogle: 'Konfigurasi login Google belum disertakan dalam paket Bridge ini. Minta build yang sudah diperbaiki dari pengembang.',
    rejectedClient: 'Google menolak konfigurasi login Bridge. Laporkan kode GOOGLE_CLIENT_REJECTED kepada pengembang.',
    qrOnly: 'Kode manual tidak tersedia. Pindai QR dari HP.',
    limit: 'Daftar ini dapat memuat hingga 32 instalasi game.',
    login: 'Di browser, masuk dengan akun Google yang terhubung ke Cloud Save di HP.',
    checkingGame: 'Memeriksa game {current} dari {total}…',
    checkedGames: '{completed} dari {total} game selesai diperiksa',
    connecting: 'Menyiapkan koneksi HP…',
    failure: 'Periksa pengaturan dan coba lagi.',
  },
  en: {
    stopped: 'Not connected', starting: 'Starting…', running: 'Running', stopping: 'Stopping…', error: 'Not connected',
    theme: 'Theme', systemTheme: 'System', lightTheme: 'Light', darkTheme: 'Dark', language: 'Language',
    code: 'Show code', network: 'Play on your phone', import: 'Import settings',
    lan: 'Use the same home network. Your PC can use Ethernet while your phone uses Wi-Fi. Sign in to Cloud Save in Arisa32, then use the same Google account on this PC.',
    pc: 'PC network', phone: 'Restrict to this phone IP (optional)', desktop: 'Desktop JSON (optional)',
    auto: 'Automatic', advanced: 'Advanced settings', developer: 'Google settings for developers',
    googleHelp: 'Leave this field empty to use the built-in sign-in configuration. The JSON file option is for developers.',
    available: 'Network detected', offline: 'Connect this PC to your home Wi-Fi or Ethernet.', retry: 'Check network again',
    waiting: 'Scan with your phone', scan: 'In Arisa32, select Add game, Play from PC, then Scan QR or Enter code.\n\nArisa32 uses your Cloud Save account. Keep this code private.',
    renew: 'New code', expires: 'Code expires in', authorizing: 'Checking your Cloud Save account…',
    authorizeHelp: 'Keep Arisa32 open on your phone. If you cancel, create a new code.',
    connected: 'Phone connected', chooseGame: 'Open Game Library on your phone and choose a game marked Remote Play. You can switch games without scanning again.',
    playing: 'Playing on your phone', playingHelp: 'Keep the PC awake. Close the game on your phone before opening or changing its files on the PC. Saves stay on the phone.',
    preparing: 'Preparing the game on your phone', preparingHelp: 'Bridge is checking and borrowing the game files. Keep both apps open until the game is ready.',
    inUse: 'In use on your phone. Close the game on your phone to change its profile or remove it from the list.',
    ended: 'No active connection', endedHelp: 'The code is no longer valid. Create a new one to connect your phone.',
    confirm: 'Disconnecting closes the game on your phone. Save your progress on the phone first.', disconnect: 'Disconnect',
    games: 'Games on this PC', add: 'Add game', browse: 'Browse', profile: 'Game profile', choose: 'Choose a title…',
    manage: 'Manage games', applyGames: 'Apply changes', updated: 'Game list updated.',
    editHelp: 'The game in use on your phone stays locked in the list. You can add or remove other games. Removing a game keeps its files and saves.',
    noShared: 'No games are shared. Select Manage games to add one.',
    empty: 'Select the game’s main EXE. Its folder must also contain AdvData.',
    remove: 'Remove from list', quit: 'Quit', check: 'Check games', save: 'Save', start: 'Sign in with Google', stop: 'Stop', cancel: 'Cancel',
    saved: 'Settings saved on this PC.', checking: 'Checking game files…', assets: 'assets',
    tray: 'Closing or minimizing this window keeps Bridge running. Use the tray icon or launch the app again to reopen it.',
    noTray: 'System tray unavailable. Minimize this window to keep Bridge running.',
    unix: 'Keep the game closed and its files unchanged while playing. Other apps can ignore file locks.',
    unavailable: 'Open Arisa32 Bridge from the desktop app.', needGames: 'Add at least one game.',
    needProfile: 'Choose a profile for each game.', duplicate: 'This game is already on the list.',
    profileUnavailable: 'Remote Play is unavailable for {name}. Its Android profile and PC save format have not been verified. The existing entry is preserved. Remove it from the shared list to continue.',
    remoteUnavailable: 'Remote Play unavailable',
    badAddress: 'Check the selected PC network or clear the optional phone IP restriction.',
    missingOAuth: 'Check the Google settings for Arisa32 Bridge on this PC.',
    badDesktop: 'Select the matching Arisa32 Bridge Desktop client JSON file.',
    unconfiguredGoogle: 'This Bridge package is missing its Google sign-in configuration. Ask the developer for a corrected build.',
    rejectedClient: 'Google rejected the Bridge sign-in configuration. Report GOOGLE_CLIENT_REJECTED to the developer.',
    qrOnly: 'Manual code unavailable. Scan the QR with your phone.',
    limit: 'You can add up to 32 game installations.',
    login: 'In your browser, sign in with the Google account connected to Cloud Save on your phone.',
    checkingGame: 'Checking game {current} of {total}…',
    checkedGames: '{completed} of {total} games checked',
    connecting: 'Preparing the phone connection…',
    failure: 'Check your settings and try again.',
  },
};

const native = window.__TAURI__;
const invoke = (command, args) => native.core.invoke(command, args);
let profiles = new Map();
let profilePolicies = new Map();
let games = [];
let previousGames = null;
let phase = 'stopped';
let busy = true;
let revision = 0;
let networks = [];
let lastCode = '';
let connected = false;
let protectedGame = null;
let timer;
let language = localStorage.getItem('language') === 'en' ? 'en' : 'id';
const t = key => messages[language][key];

function report(message, error = false) {
  $('message').textContent = message;
  $('message').classList.toggle('error', error);
}

function failure(error) {
  const detail = String(error);
  if (detail === 'game in use') return report(t('inUse'), true);
  if (detail.includes('no local network')) return report(t('badAddress'), true);
  if (detail.includes('Google desktop login is not configured in this build')) return report(t('unconfiguredGoogle'), true);
  if (detail.includes('rejected desktop OAuth')) return report(t('rejectedClient'), true);
  if (detail.includes('desktop OAuth JSON')) return report(t('badDesktop'), true);
  if (detail.includes('googleapis.com') || detail.includes('cannot open browser')) {
    return report(language === 'id' ? 'Periksa browser dan koneksi internet di PC, lalu masuk lagi.' : 'Check your browser and internet connection, then sign in again.', true);
  }
  if (/OAuth|google client/i.test(detail)) return report(t('missingOAuth'), true);
  const localized = {
    'AdvData missing beside EXE': 'Folder AdvData tidak ditemukan di samping EXE.',
    'Ambiguous AdvData directory': 'Ada lebih dari satu folder AdvData di samping EXE.',
    'duplicate game and profile': 'Game dengan profil yang sama sudah ada dalam daftar.',
    'library busy': 'Daftar game sedang diperbarui. Tunggu sebentar, lalu coba lagi.',
    'Bridge stopped': 'Bridge sudah berhenti. Simpan daftar di halaman utama.',
    'Bridge running; use Manage games': 'Bridge sedang aktif. Gunakan Kelola game untuk mengubah daftar.',
    'use the physical LAN address of this PC and one phone on the same private subnet': 'Periksa alamat PC dan HP. Keduanya harus memakai jaringan lokal yang sama.',
    'Google login timed out': 'Waktu untuk masuk ke Google habis.',
    'Google login cancelled': 'Login Google dibatalkan.',
    'Google login verification failed': 'Google tidak dapat memverifikasi login. Coba masuk lagi.',
  };
  const reason = language === 'id' && Object.prototype.hasOwnProperty.call(localized, detail) ? localized[detail] : detail;
  report(t('failure') + ' ' + reason, true);
}

function controls() {
  const updating = window.bridgeUpdates.busy;
  const active = ['starting', 'running', 'stopping'].includes(phase);
  const editing = previousGames !== null;
  $('editor').disabled = busy || updating || (active && !editing);
  $('editor').hidden = phase === 'running' && !editing;
  $('manage').disabled = busy || phase !== 'running';
  $('manage').setAttribute('aria-expanded', String(editing));
  $('editHelp').hidden = !editing;
  $('tray').hidden = editing;
  $('connection').hidden = $('advanced').hidden = editing;
  $('cancelEdit').hidden = $('applyGames').hidden = !editing;
  $('cancelEdit').disabled = busy;
  $('applyGames').disabled = busy;
  $('quit').hidden = editing;
  $('quit').disabled = busy || updating;
  $('language').disabled = busy;
  $('add').disabled = games.length >= 32;
  $('add').classList.toggle('primary', !games.length);
  $('check').disabled = busy || active || !games.length;
  $('save').disabled = busy || active || updating;
  $('save').hidden = active;
  $('start').disabled = busy || active || updating;
  $('start').hidden = active || !games.length;
  $('renew').disabled = busy || connected;
  $('stop').hidden = !active || editing;
  $('stop').disabled = busy || phase === 'stopping';
  $('stop').textContent = t(phase === 'starting' ? 'cancel' : connected ? 'disconnect' : 'stop');
  window.bridgeUpdates.setBridgeState(phase, busy);
}

function drawQr(modules) {
  const side = Math.sqrt(modules.length);
  const canvas = $('qr');
  const ctx = canvas.getContext('2d');
  canvas.width = canvas.height = (side + 8) * 8;
  ctx.fillStyle = 'white';
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.fillStyle = 'black';
  modules.forEach((dark, index) => {
    if (dark) ctx.fillRect((4 + index % side) * 8, (4 + Math.floor(index / side)) * 8, 8, 8);
  });
}

async function pairing(connection, current) {
  const code = connection?.code || '';
  if (lastCode !== code) {
    lastCode = '';
    $('manual').open = false;
    $('pin').textContent = '';
    $('qr').width = 246;
    if (code) {
      const modules = await invoke('pairing_qr');
      if (revision !== current || !modules) return;
      drawQr(modules);
      const digits = connection.manual || '';
      $('manual').hidden = !/^[0-9]{16}$/.test(digits);
      if (!$('manual').hidden) {
        for (const group of digits.match(/.{4}/g)) {
          const box = document.createElement('span');
          box.textContent = group;
          $('pin').appendChild(box);
        }
      }
      lastCode = code;
    }
  }
  $('scan').hidden = !code;
  connected = connection?.state === 'connected';
  $('pair').hidden = !connection || previousGames !== null;
  if (!connection) return;
  const state = connection.preparing ? 'preparing' : Number.isInteger(connection.game) ? 'playing' : connection.state;
  const help = {waiting: 'scan', authorizing: 'authorizeHelp', connected: 'chooseGame', playing: 'playingHelp', preparing: 'preparingHelp', ended: 'endedHelp'};
  const title = state === 'playing' || state === 'preparing' ? connection.title || t(state) : t(state);
  if ($('step').textContent !== title) $('step').textContent = title;
  $('status').textContent = t(connected ? state : 'running');
  const empty = state === 'connected' && !(previousGames ?? games).length;
  $('help').textContent = code && $('manual').hidden ? t('scan').split('\n')[0] + '\n\n' + t('qrOnly') : t(empty ? 'noShared' : help[state]);
  const s = connection.seconds;
  $('countdown').textContent = code ? t('expires') + ' ' + Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0') : '';
  $('renew').hidden = connected;
  $('renew').classList.toggle('primary', state === 'ended');
}

async function refresh() {
  clearTimeout(timer);
  const current = ++revision;
  const [status, connection] = await invoke('bridge_status');
  if (current !== revision) return;
  if (status.phase === 'running' && phase !== status.phase) document.querySelector('main').scrollTop = 0;
  const changed = phase !== status.phase;
  phase = status.phase;
  updateProtection(connection?.in_use || null);
  if (phase !== 'running' && previousGames !== null) finishEditing(false);
  $('status').textContent = t(phase);
  $('status').dataset.phase = phase;
  await pairing(connection, current);
  if (current !== revision) return;
  if (phase === 'error') failure(status.detail);
  else if (phase === 'starting') startup(status.detail);
  else if (changed) report('');
  $('startupProgress').hidden = phase !== 'starting';
  controls();
  if (['starting', 'running', 'stopping'].includes(phase) && !document.hidden) timer = setTimeout(() => refresh().catch(failure), 1000);
}

function startup(detail) {
  const progress = $('startupProgress');
  const checking = detail?.step === 'checking';
  progress.style.visibility = checking ? 'visible' : 'hidden';
  if (!checking) return report(t(detail?.step === 'connecting' ? 'connecting' : 'login'));
  progress.max = detail.total;
  progress.value = detail.completed;
  const counts = template => template.replace('{current}', detail.completed + 1)
    .replace('{completed}', detail.completed).replace('{total}', detail.total);
  progress.setAttribute('aria-valuetext', counts(t('checkedGames')));
  report(counts(t('checkingGame')) + '\n' + detail.title);
}

function renderGames() {
  const list = $('games');
  list.textContent = '';
  $('empty').hidden = games.length > 0;
  games.forEach((game, index) => {
    const row = $('game').content.firstElementChild.cloneNode(true);
    row.querySelector('label span').textContent = t('profile');
    const select = row.querySelector('select');
    select.add(new Option(t('choose'), ''));
    for (const [id, title] of profiles) select.add(new Option(title, id));
    const policy = profilePolicies.get(game.profile);
    if (policy?.remote_play_policy === 'deny') {
      const option = new Option(policy.display_name + ' (' + t('remoteUnavailable') + ')', game.profile);
      option.disabled = true;
      select.add(option);
    }
    select.value = profiles.has(game.profile) || policy ? game.profile : '';
    select.onchange = () => {
      game.profile = select.value;
      game.name = profiles.get(select.value) || '';
      report('');
    };
    row.querySelector('strong').textContent = game.executable;
    row.querySelector('.path').textContent = game.data;
    const remove = row.querySelector('button');
    remove.textContent = t('remove');
    remove.setAttribute('aria-label', t('remove') + ' ' + game.executable);
    remove.onclick = () => {
      if (isProtected(game)) return report(t('inUse'), true);
      games.splice(index, 1);
      renderGames();
      report('');
      const next = list.children[index] || list.lastElementChild;
      (next?.querySelector('button') || $('add')).focus();
    };
    list.appendChild(row);
  });
  renderProtection();
  controls();
}

function sameInstallation(first, second) {
  return first && second && first.data === second.data && first.executable === second.executable;
}

function isProtected(game) {
  return sameInstallation(game, protectedGame);
}

function renderProtection() {
  [...$('games').children].forEach((row, index) => {
    const locked = isProtected(games[index]);
    const note = row.querySelector('.in-use');
    note.id = 'in-use-' + index;
    note.textContent = locked ? t('inUse') : '';
    note.hidden = !locked;
    for (const control of row.querySelectorAll('select, button')) {
      control.disabled = locked;
      if (locked) control.setAttribute('aria-describedby', note.id);
      else control.removeAttribute('aria-describedby');
    }
  });
}

function updateProtection(game) {
  protectedGame = game;
  let restored = false;
  if (game && previousGames !== null) {
    const draft = games.find(candidate => sameInstallation(candidate, game));
    if (!draft) {
      const position = previousGames.findIndex(candidate => sameInstallation(candidate, game));
      games.splice(position < 0 ? games.length : position, 0, {...game});
      restored = true;
    } else if (draft.profile !== game.profile || draft.name !== game.name) {
      Object.assign(draft, game);
      restored = true;
    }
  }
  if (restored) {
    renderGames();
    report(t('inUse'), true);
  } else {
    renderProtection();
  }
}

async function translate() {
  document.documentElement.lang = language;
  $('language').value = language;
  $('theme').value = window.bridgeTheme.preference;
  window.bridgeUpdates.translate(language);
  document.querySelectorAll('[data-i18n]').forEach(node => { node.textContent = t(node.dataset.i18n); });
  renderGames();
  if (!native) throw new Error(t('unavailable'));
  renderNetworks($('pc').value);
  const [tray, unix] = await invoke('platform', {indonesian: language === 'id'});
  $('tray').textContent = t(tray ? 'tray' : 'noTray');
  $('unix').hidden = !unix;
  await refresh();
}

function renderNetworks(preference) {
  const select = $('pc');
  select.replaceChildren(new Option(t('auto'), ''));
  networks.forEach(({name, pc}) => select.add(new Option(name + ' (' + pc + ')', pc)));
  if (preference && !networks.some(n => n.pc === preference)) select.add(new Option(preference, preference));
  select.value = preference || '';
  const active = preference ? networks.find(n => n.pc === preference) : networks[0];
  $('networkStatus').textContent = active ? t('available') + ' · ' + active.name : t(preference ? 'badAddress' : 'offline');
  $('networkStatus').classList.toggle('error', !active);
  $('retry').hidden = !!active;
}

async function detect() {
  networks = await invoke('lan_networks');
  renderNetworks($('pc').value);
}

function populate(config) {
  if (!config) return;
  if (config.games.length > 32) throw new Error(t('limit'));
  renderNetworks(config.pc);
  $('phone').value = config.phone || '';
  $('desktop').value = config.desktop_json;
  games = config.games;
  renderGames();
}

function privateIp(address) {
  const parts = address.split('.');
  if (parts.length !== 4 || !parts.every(p => /^(0|[1-9][0-9]{0,2})$/.test(p) && Number(p) <= 255)) return false;
  const [a, b] = parts.map(Number);
  return a === 10 || (a === 192 && b === 168) || (a === 172 && b >= 16 && b <= 31);
}

function validateGames() {
  if (!games.length) throw new Error(t('needGames'));
  const incomplete = games.findIndex(game => !profiles.has(game.profile));
  if (incomplete >= 0) {
    $('games').querySelectorAll('select')[incomplete].scrollIntoView({block: 'center'});
    const policy = profilePolicies.get(games[incomplete].profile);
    if (policy?.remote_play_policy === 'deny') {
      throw new Error(t('profileUnavailable').replace('{name}', policy.display_name));
    }
    throw new Error(t('needProfile'));
  }
}

function configuration(start) {
  if (start || games.length) validateGames();
  const pc = $('pc').value || null;
  const phone = $('phone').value.trim() || null;
  if (start && !networks.length) throw new Error(t('offline'));
  if ((phone && (!privateIp(phone) || pc === phone)) || (start && pc && !networks.some(n => n.pc === pc))) {
    $('advanced').open = true;
    throw new Error(t('badAddress'));
  }
  const desktop_json = $('desktop').value.trim().replace(/^"(.*)"$/, '$1');
  if (desktop_json && !/\.json$/i.test(desktop_json)) throw new Error(t('badDesktop'));
  return {pc, phone, desktop_json, games};
}

async function run(action) {
  busy = true;
  controls();
  report('');
  try {
    await action();
  } catch (error) {
    failure(error instanceof Error ? error.message : error);
  } finally {
    busy = false;
    controls();
  }
}

$('language').onchange = () => run(async () => {
  language = $('language').value;
  localStorage.setItem('language', language);
  await translate();
});
$('theme').onchange = () => {
  window.bridgeTheme.set($('theme').value);
  if (native) invoke('set_theme', {theme: window.bridgeTheme.preference}).catch(failure);
};
$('editor').oninput = () => report('');
$('manage').onclick = () => {
  if (busy || phase !== 'running' || previousGames !== null) return;
  previousGames = games;
  games = games.map(game => ({...game}));
  $('pair').hidden = true;
  $('manual').open = false;
  report('');
  renderGames();
  document.querySelector('main').scrollTop = 0;
  if ($('add').disabled) $('games').querySelector('select')?.focus();
  else $('add').focus();
};

function finishEditing(applied) {
  if (previousGames === null) return;
  if (!applied) games = previousGames;
  previousGames = null;
  $('pair').hidden = phase !== 'running';
  renderGames();
  report(applied ? t('updated') : '');
  document.querySelector('main').scrollTop = 0;
  requestAnimationFrame(() => $('manage').focus());
}

$('cancelEdit').onclick = () => finishEditing(false);
$('applyGames').onclick = () => run(async () => {
  if (previousGames === null || phase !== 'running') return;
  if (games.length) validateGames();
  report(t('checking'));
  try {
    await invoke('update_games', {games});
  } catch (error) {
    if (String(error) === 'game in use') await refresh();
    throw error;
  }
  finishEditing(true);
  await refresh();
});
$('pc').onchange = () => renderNetworks($('pc').value);
$('retry').onclick = () => run(detect);
$('import').onclick = () => run(async () => populate(await invoke('import_config')));
$('browse').onclick = () => run(async () => {
  const path = await invoke('pick_oauth');
  if (path) $('desktop').value = path;
});
$('add').onclick = () => run(async () => {
  if (games.length >= 32) throw new Error(t('limit'));
  const selected = await invoke('pick_game');
  if (!selected) return;
  const [executable, data, suggested] = selected;
  if (games.some(game => game.data === data && game.executable === executable)) throw new Error(t('duplicate'));
  games.push({profile: suggested || '', name: profiles.get(suggested) || '', data, executable});
  renderGames();
  requestAnimationFrame(() => $('games').lastElementChild.querySelector('select').focus());
});
$('check').onclick = () => run(async () => {
  validateGames();
  report(t('checking'));
  const result = await invoke('check_games', {games});
  report(result.map(line => line.replace(/assets$/, t('assets'))).join('\n'));
});
$('save').onclick = () => run(async () => {
  await invoke('save_config', {config: configuration(false)});
  report(t('saved'));
});
$('start').onclick = () => run(async () => {
  await detect();
  const config = configuration(true);
  await invoke('save_config', {config});
  await invoke('start_bridge', {config});
  await refresh();
});
$('renew').onclick = () => run(async () => {
  await invoke('renew_code');
  await refresh();
});
function end(command, confirm = connected) {
  const dialog = $('endSession');
  if (dialog.open) return;
  const proceed = confirmed => run(async () => {
    if (await invoke(command, {confirmed}) === false) return end(command, true);
    if (command !== 'quit') await refresh();
  });
  if (!confirm) return proceed(false);
  dialog.returnValue = '';
  dialog.onclose = () => { if (dialog.returnValue === 'end') proceed(true); };
  dialog.showModal();
}
$('stop').onclick = () => end('stop_bridge');
$('quit').onclick = () => end('quit');
document.addEventListener('visibilitychange', () => {
  if (document.hidden) clearTimeout(timer);
  else if (native) refresh().catch(failure);
});
document.addEventListener('updates-busy', controls);

run(async () => {
  if (native) {
    await invoke('set_theme', {theme: window.bridgeTheme.preference});
    profiles = new Map(await invoke('profiles'));
    profilePolicies = new Map((await invoke('profile_policies')).map(policy => [policy.id, policy]));
    await native.event.listen('confirm-quit', () => end('quit', true));
    await native.event.listen('bridge-changed', () => refresh().catch(failure));
    await window.bridgeUpdates.init(native, language);
  }
  await translate();
  populate(await invoke('load_config'));
  await detect();
});
