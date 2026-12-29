'use strict';

(() => {
  const system = window.matchMedia('(prefers-color-scheme: dark)');
  const choices = ['system', 'light', 'dark'];
  let preference = 'system';
  try {
    const saved = localStorage.getItem('theme');
    if (choices.includes(saved)) preference = saved;
  } catch {}

  function apply() {
    const effective = preference === 'system' ? (system.matches ? 'dark' : 'light') : preference;
    document.documentElement.dataset.theme = effective;
    document.documentElement.style.colorScheme = effective;
  }

  window.bridgeTheme = {
    get preference() { return preference; },
    set(value) {
      if (!choices.includes(value)) return;
      preference = value;
      try { localStorage.setItem('theme', value); } catch {}
      apply();
    },
  };
  system.addEventListener('change', apply);
  apply();
})();
