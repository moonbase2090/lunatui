// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

// Without this script every mode shows in the gallery. With it, the picker narrows the
// gallery to one mode, and remembers the choice for the next visit.
(() => {
  const controls = document.querySelector('[data-chart-mode-controls]');
  if (!controls) return;
  const radios = [...controls.querySelectorAll('input[name="chart-mode"]')];
  const tiles = [...document.querySelectorAll('[data-chart-mode]')];
  const lists = [...document.querySelectorAll('[data-chart-modes]')];
  const preferenceKey = 'lunatui-chart-mode';
  let mode = 'all';
  try {
    const saved = localStorage.getItem(preferenceKey);
    if (radios.some(radio => radio.value === saved)) mode = saved;
  } catch { /* Storage is optional. */ }

  function render() {
    for (const tile of tiles) tile.parentElement.hidden = mode !== 'all' && tile.dataset.chartMode !== mode;
    for (const list of lists) {
      const shown = [...list.children].some(item => !item.hidden);
      // The heading and note that introduce a list go with it.
      for (let el = list.previousElementSibling; el && el.matches('.chart-modes-h, .chart-modes-note'); el = el.previousElementSibling) el.hidden = !shown;
    }
    document.querySelector('#chart-modes').classList.toggle('chart-mode-single', mode !== 'all');
  }

  radios.find(radio => radio.value === mode).checked = true;
  controls.addEventListener('change', () => {
    mode = radios.find(radio => radio.checked).value;
    try { localStorage.setItem(preferenceKey, mode); } catch { /* Storage is optional. */ }
    render();
  });
  controls.hidden = false;
  render();
})();
