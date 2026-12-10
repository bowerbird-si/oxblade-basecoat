(() => {
  if (window.__oxbladeBasecoatInit) return;
  window.__oxbladeBasecoatInit = true;

  const componentMarker = 'data-basecoat-component';
  const bindingSelectors = {
    command: ['header input', '[role="menu"]'],
    'dropdown-menu': [':scope > button', ':scope > [data-popover]', ':scope > [data-popover] [role="menu"]'],
  };
  const tracked = ['command', 'dropdown-menu', 'tabs', 'sidebar', 'drawer', 'toaster', 'toast'];
  const markers = tracked.map((name) => `data-${name}-initialized`);
  const mounted = new WeakMap();
  const bindings = (node, name) => (bindingSelectors[name] || []).map((selector) => node.querySelector(selector));

  // Basecoat emits this before it writes data-basecoat-component. Keep the actual
  // listener targets so a morph replacing one can tear down the old binding.
  document.addEventListener('basecoat:initialized', (event) => {
    const node = event.target;
    const name = tracked.find((name, i) => node.hasAttribute(markers[i]));
    if (name) mounted.set(node, { name, nodes: bindings(node, name) });
  }, true);

  const destroy = (node, name) => {
    node._destroy?.();
    delete node._destroy;
    mounted.delete(node);
    node.removeAttribute(`data-${name}-initialized`);
    node.removeAttribute(componentMarker);
  };

  function observeMorphs() {
    const basecoat = window.basecoat;
    if (!basecoat) return;
    let body = document.body;

    for (const node of body.querySelectorAll(`[${componentMarker}]`)) {
      const name = node.dataset.basecoatComponent;
      if (tracked.includes(name) && !mounted.has(node)) mounted.set(node, { name, nodes: bindings(node, name) });
    }

    new MutationObserver((records) => {
      // Restore markers before scanning a new body, including for nodes that
      // were preserved and moved into it by the navigation library.
      for (const { target, attributeName } of records) {
        if (!target.isConnected || typeof target._destroy !== 'function' ||
            (attributeName !== componentMarker && !markers.includes(attributeName))) continue;
        const state = mounted.get(target);
        if (!state) continue;
        const initialized = `data-${state.name}-initialized`;
        if (!target.hasAttribute(initialized)) target.setAttribute(initialized, 'true');
        if (target.dataset.basecoatComponent !== state.name) target.dataset.basecoatComponent = state.name;
      }

      if (body !== document.body && document.body) {
        // wire:navigate can replace the body itself. The upstream observer is
        // attached to the old body, so it cannot see this removal or insertion.
        basecoat.stop();
        for (const node of [...body.querySelectorAll(`[${componentMarker}]`)].reverse()) {
          if (!node.isConnected) destroy(node, node.dataset.basecoatComponent);
        }
        body = document.body;
        basecoat.initAll();
        basecoat.start();
      }

      const changed = new Set();
      for (const { target, attributeName } of records) {
        if (!target.isConnected || attributeName === componentMarker || markers.includes(attributeName)) continue;
        for (let node = target; node && node !== body; node = node.parentElement) {
          const name = mounted.get(node)?.name;
          if (!name) continue;
          if (attributeName === 'aria-hidden') {
            // The automatic filter writes aria-hidden itself. Only the manual
            // filter reads it as input, without writing it back.
            if (name === 'command' && node.dataset.filter === 'manual' &&
                target.matches('[role="menuitem"]')) changed.add(node);
          } else if (node.refresh) {
            changed.add(node);
          }
        }
      }

      const rebind = new Set();
      for (const node of changed) {
        const { name, nodes } = mounted.get(node);
        if (bindings(node, name).some((bound, i) => bound !== nodes[i])) {
          destroy(node, name);
          rebind.add(name);
        } else {
          if (name === 'command') {
            // A reordered result list can otherwise leave the previous
            // active class on an item at a different index.
            nodes[1]?.querySelectorAll('[role="menuitem"].active').forEach((item) => item.classList.remove('active'));
          }
          basecoat.refresh(node);
        }
      }
      for (const name of rebind) basecoat.init(name);
    }).observe(document, {
      subtree: true,
      childList: true,
      characterData: true,
      attributes: true,
      attributeFilter: [componentMarker, ...markers, 'data-filter', 'data-keywords', 'data-force',
        'aria-hidden', 'aria-disabled', 'data-disabled', 'disabled'],
    });

    // The usual deferred script runs before Basecoat's DOMContentLoaded scan.
    // Also cover a companion loaded dynamically after that scan.
    basecoat.initAll();
    basecoat.start();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', observeMorphs, { once: true });
  } else {
    observeMorphs();
  }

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
