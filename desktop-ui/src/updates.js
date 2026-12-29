'use strict';

window.bridgeUpdates = (() => {
  const strings = {
    id: {
      heading: 'Pembaruan aplikasi', automatic: 'Periksa pembaruan otomatis',
      explanation: 'Periksa saat aplikasi dibuka dan setiap 6 jam ketika Bridge berhenti. Unduhan dan pemasangan selalu menunggu persetujuan Anda. Pemeriksaan manual tetap tersedia saat opsi ini dimatikan.',
      installed: 'Versi terpasang', check: 'Periksa sekarang', install: 'Unduh dan pasang', cancel: 'Batalkan',
      confirm: 'Bridge akan mengunduh paket, memeriksa tanda tangannya, lalu memasang pembaruan dan membuka ulang aplikasi. Game dan simpanan tidak dihapus. Sistem mungkin meminta izin administrator.',
      wait: 'Kembali ke pustaka di HP, lalu hentikan koneksi Bridge sebelum memasang pembaruan.',
      idle: 'Belum diperiksa.', checking: 'Memeriksa versi terbaru…', current: 'Anda memakai versi terbaru yang diterbitkan.',
      available: 'Versi {version} tersedia.', downloading: 'Mengunduh pembaruan…', installing: 'Memasang pembaruan. Tunggu hingga aplikasi terbuka kembali.',
      unpublished: 'Paket pembaruan otomatis belum diterbitkan. Periksa lagi setelah rilis berikutnya.',
      check_error: 'Pembaruan belum dapat diperiksa. Periksa internet dan coba lagi.',
      install_error: 'Pembaruan gagal dipasang atau dibatalkan. Periksa koneksi dan izin pemasangan, lalu periksa lagi. Aplikasi tidak akan dilanjutkan dengan paket yang gagal diverifikasi.',
      settings_error: 'Pengaturan pembaruan tidak dapat dibaca. Pilih kembali opsi pemeriksaan otomatis untuk menyimpannya.',
      settings_save_error: 'Pengaturan pembaruan belum tersimpan. Periksa izin folder aplikasi dan coba lagi.',
    },
    en: {
      heading: 'App updates', automatic: 'Check for updates automatically',
      explanation: 'Check after opening the app and every 6 hours while Bridge is stopped. Downloads and installation always need your approval. You can still check manually when this option is off.',
      installed: 'Installed version', check: 'Check now', install: 'Download and install', cancel: 'Cancel',
      confirm: 'Bridge will download the package, verify its signature, install the update and reopen. Games and saves are kept. Your system may ask for administrator permission.',
      wait: 'Return to the library on your phone, then stop the Bridge connection before installing an update.',
      idle: 'Not checked yet.', checking: 'Checking for a newer version…', current: 'You have the latest published version.',
      available: 'Version {version} is available.', downloading: 'Downloading the update…', installing: 'Installing the update. Wait for the app to reopen.',
      unpublished: 'Automatic update packages have not been published yet. Check again after the next release.',
      check_error: 'Could not check for updates. Check your internet connection and try again.',
      install_error: 'The update failed or was cancelled. Check your connection and installation permissions, then check again. A package that fails verification will not be installed.',
      settings_error: 'Could not read update settings. Choose your automatic check preference again to save it.',
      settings_save_error: 'Update settings were not saved. Check the app folder permissions and try again.',
    },
  };
  const element = id => document.getElementById(id);
  let language = 'id';
  let native;
  let bridgePhase = 'stopped';
  let appBusy = true;
  let saving = false;
  let localError = '';
  let snapshot = {automatic: false, current: '', phase: 'idle', version: null, downloaded: 0, total: null};
  const busy = () => ['downloading', 'installing'].includes(snapshot.phase);
  const text = key => (strings[language][key] || strings[language].check_error).replace('{version}', snapshot.version || '');

  function render() {
    element('updates').querySelector('summary').textContent = text('heading') + (snapshot.phase === 'available' ? ' · ' + text('available') : '');
    element('currentVersion').textContent = snapshot.current ? text('installed') + ' ' + snapshot.current : '';
    element('automaticUpdates').checked = snapshot.automatic;
    element('automaticUpdates').disabled = !native || saving;
    element('checkUpdate').disabled = !native || busy() || snapshot.phase === 'checking';
    element('installUpdate').hidden = snapshot.phase !== 'available';
    const stopped = ['stopped', 'error'].includes(bridgePhase);
    element('installUpdate').disabled = !stopped || appBusy;
    element('updateWait').hidden = snapshot.phase !== 'available' || stopped;
    const status = element('updateStatus');
    status.textContent = text(localError || snapshot.phase);
    status.classList.toggle('error', !!localError || snapshot.phase.endsWith('_error'));
    const progress = element('updateProgress');
    progress.hidden = snapshot.phase !== 'downloading';
    if (snapshot.phase === 'downloading' && snapshot.total > 0) {
      progress.max = snapshot.total;
      progress.value = snapshot.downloaded;
      status.textContent += ' ' + Math.min(100, Math.floor(snapshot.downloaded / snapshot.total * 100)) + '%';
    } else progress.removeAttribute('value');
  }

  function accept(value) {
    const wasBusy = busy();
    snapshot = value;
    localError = '';
    render();
    if (wasBusy !== busy()) document.dispatchEvent(new Event('updates-busy'));
  }

  async function init(api, selectedLanguage) {
    native = api;
    language = selectedLanguage;
    await native.event.listen('update-changed', event => accept(event.payload));
    await native.event.listen('update-busy', () => { element('updates').open = true; element('updateStatus').focus(); });
    accept(await native.core.invoke('update_status'));
    element('automaticUpdates').onchange = async () => {
      const automatic = element('automaticUpdates').checked;
      saving = true;
      render();
      try {
        await native.core.invoke('set_automatic_updates', {automatic});
        accept(await native.core.invoke('update_status'));
      } catch { localError = 'settings_save_error'; }
      finally { saving = false; render(); }
    };
    element('checkUpdate').onclick = async () => {
      localError = '';
      snapshot.phase = 'checking';
      render();
      try {
        await native.core.invoke('check_update', {automatic: false});
        accept(await native.core.invoke('update_status'));
      } catch { snapshot.phase = 'check_error'; render(); }
    };
    element('installUpdate').onclick = () => {
      const dialog = element('confirmUpdate');
      dialog.returnValue = '';
      dialog.onclose = async () => {
        if (dialog.returnValue !== 'install') return;
        try { await native.core.invoke('install_update'); }
        catch { localError = 'install_error'; }
        finally {
          try {
            const value = await native.core.invoke('update_status');
            const error = localError;
            accept(value);
            localError = error;
          } catch {
            snapshot.phase = 'install_error';
            localError = 'install_error';
            document.dispatchEvent(new Event('updates-busy'));
          }
          render();
        }
      };
      dialog.showModal();
    };
    render();
  }

  return {
    init, get busy() { return busy(); },
    translate(value) {
      language = value;
      document.querySelectorAll('[data-update-i18n]').forEach(node => {node.textContent = text(node.dataset.updateI18n);});
      render();
    },
    setBridgeState(phase, blocked) { bridgePhase = phase; appBusy = blocked; render(); },
  };
})();
