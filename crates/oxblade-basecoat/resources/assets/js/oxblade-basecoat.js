(() => {
  if (window.__oxbladeBasecoatInit) return;
  window.__oxbladeBasecoatInit = true;

  document.addEventListener('pointerdown', (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const dialog = target.closest('dialog[data-bc-backdrop-close]');
    if (dialog instanceof HTMLDialogElement) {
      dialog.dataset.bcBackdropPress = String(target === dialog);
    }
  });

  document.addEventListener('click', (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;

    if (
      target instanceof HTMLDialogElement &&
      target.hasAttribute('data-bc-backdrop-close')
    ) {
      const pressed = target.dataset.bcBackdropPress === 'true';
      delete target.dataset.bcBackdropPress;
      if (pressed) target.close();
      return;
    }

    const opener = target.closest('[data-bc-dialog-open]');
    if (opener) {
      const id = opener.getAttribute('data-bc-dialog-open');
      if (id) {
        const dialog = document.getElementById(id);
        if (dialog instanceof HTMLDialogElement && !dialog.open) dialog.showModal();
      }
      return;
    }

    const closer = target.closest('[data-bc-dialog-close]');
    if (closer) {
      const dialog = closer.closest('dialog');
      if (dialog instanceof HTMLDialogElement) dialog.close();
      return;
    }

    const themeBtn = target.closest('[data-bc-theme-toggle]');
    if (themeBtn && window.basecoat && window.basecoat.theme) {
      window.basecoat.theme.toggle();
    }
  });
})();
