(() => {
  if (window.__oxbladeBasecoatInit) return;
  window.__oxbladeBasecoatInit = true;

  const componentMarker = 'data-basecoat-component';
  const bindingSelectors = {
    command: ['header input', '[role="menu"]'],
    'dropdown-menu': [':scope > button', ':scope > [data-popover]', ':scope > [data-popover] [role="menu"]'],
  };
  const allComponents = [
    'accordion', 'carousel', 'chart', 'code-block', 'combobox', 'command', 'drawer',
    'dropdown-menu', 'input-otp', 'popover', 'range', 'select', 'sidebar', 'tabs',
    'toast', 'toaster',
  ];
  const refreshable = new Set(['command', 'dropdown-menu', 'tabs']);
  const markers = allComponents.map((name) => `data-${name}-initialized`);
  const staleSelector = `[${componentMarker}],${markers.map((marker) => `[${marker}]`).join(',')}`;
  const mounted = new WeakMap();
  const pending = new WeakMap();
  const bindings = (node, name) => (bindingSelectors[name] || []).map((selector) => node.querySelector(selector));

  const inferName = (node) => {
    const explicit = node.dataset?.basecoatComponent;
    if (explicit) return explicit;
    const known = allComponents.find((name, i) => node.hasAttribute(markers[i]));
    if (known) return known;
    for (const attr of node.attributes || []) {
      if (attr.name.startsWith('data-') && attr.name.endsWith('-initialized')) {
        return attr.name.slice(5, -12);
      }
    }
    return null;
  };

  const track = (node, name) => {
    if (!name) return;
    pending.delete(node);
    mounted.set(node, { name, nodes: bindings(node, name) });
  };

  // Basecoat emits this before it writes data-basecoat-component. Track every
  // initialized controller so morphs never drop teardown markers or bindings.
  document.addEventListener('basecoat:initialized', (event) => {
    const node = event.target;
    if (!(node instanceof Element)) return;
    track(node, inferName(node));
  }, true);

  const destroy = (node, name) => {
    const resolved = name || mounted.get(node)?.name || inferName(node);
    if (typeof node._destroy === 'function') node._destroy();
    delete node._destroy;
    mounted.delete(node);
    if (resolved) node.removeAttribute(`data-${resolved}-initialized`);
    node.removeAttribute(componentMarker);
  };

  const isOwnedController = (node) =>
    typeof node._destroy === 'function' && (mounted.has(node) || Boolean(node.dataset?.basecoatComponent));

  const stripStaleMarkers = (root) => {
    if (!(root instanceof Element)) return false;
    let stripped = false;
    const candidates = root.matches(staleSelector)
      ? [root, ...root.querySelectorAll(staleSelector)]
      : [...root.querySelectorAll(staleSelector)];
    for (const node of candidates) {
      if (isOwnedController(node)) continue;
      if (node.hasAttribute(componentMarker)) {
        node.removeAttribute(componentMarker);
        stripped = true;
      }
      for (const attr of [...node.attributes]) {
        if (attr.name.startsWith('data-') && attr.name.endsWith('-initialized')) {
          node.removeAttribute(attr.name);
          stripped = true;
        }
      }
    }
    return stripped;
  };

  const teardownDisconnected = (root) => {
    if (!(root instanceof Element)) return;
    const nodes = [root, ...root.querySelectorAll('*')];
    for (const node of nodes.reverse()) {
      if (!node.isConnected && isOwnedController(node)) {
        destroy(node, mounted.get(node)?.name || node.dataset.basecoatComponent);
      }
    }
  };

  function observeMorphs() {
    const basecoat = window.basecoat;
    if (!basecoat) return;
    let body = document.body;

    stripStaleMarkers(body);
    for (const node of body.querySelectorAll(`[${componentMarker}]`)) {
      if (typeof node._destroy === 'function' && !mounted.has(node)) {
        track(node, node.dataset.basecoatComponent);
      }
    }

    new MutationObserver((records) => {
      // Track controllers that do not emit basecoat:initialized (e.g. chart, range)
      // and restore markers stripped by a morph on any live controller.
      for (const { target, attributeName } of records) {
        if (!(target instanceof Element) || !target.isConnected) continue;
        if (attributeName === componentMarker && typeof target._destroy === 'function' &&
            target.dataset.basecoatComponent && !mounted.has(target)) {
          track(target, target.dataset.basecoatComponent);
          continue;
        }
        if (typeof target._destroy !== 'function' ||
            (attributeName !== componentMarker && !markers.includes(attributeName))) continue;
        const state = mounted.get(target);
        if (!state) continue;
        const initialized = `data-${state.name}-initialized`;
        if (!target.hasAttribute(initialized)) target.setAttribute(initialized, 'true');
        if (target.dataset.basecoatComponent !== state.name) target.dataset.basecoatComponent = state.name;
      }

      // Ensure removed live controllers always run _destroy even if a morph
      // stripped data-basecoat-component in the same mutation batch.
      for (const { removedNodes } of records) {
        for (const removed of removedNodes) teardownDisconnected(removed);
      }

      let needsInitAll = false;
      if (body !== document.body && document.body) {
        // wire:navigate can replace document.body itself (including history
        // restores from cached outerHTML with stale data-*-initialized attrs).
        basecoat.stop();
        teardownDisconnected(body);
        body = document.body;
        stripStaleMarkers(body);
        basecoat.initAll();
        basecoat.start();
      } else {
        for (const { addedNodes } of records) {
          for (const added of addedNodes) {
            if (added instanceof Element && added.isConnected && stripStaleMarkers(added)) {
              needsInitAll = true;
            }
          }
        }
      }

      const changed = new Set();
      const rebind = new Set();
      const checkPending = (start) => {
        for (let node = start; node instanceof Element && node !== body; node = node.parentElement) {
          const pendingName = pending.get(node);
          if (pendingName && bindings(node, pendingName).every(Boolean)) {
            pending.delete(node);
            if (typeof node._destroy !== 'function') {
              node.removeAttribute(componentMarker);
              node.removeAttribute(`data-${pendingName}-initialized`);
            }
            rebind.add(pendingName);
          }
        }
      };

      for (const { target, attributeName, addedNodes } of records) {
        const start = target instanceof Element ? target : target.parentElement;
        if (start instanceof Element && start.isConnected) {
          checkPending(start);
          for (const added of addedNodes) {
            if (added instanceof Element && added.isConnected) checkPending(added);
          }
        }
        if (!(start instanceof Element) || !start.isConnected ||
            attributeName === componentMarker || markers.includes(attributeName)) continue;
        for (let node = start; node && node !== body; node = node.parentElement) {
          const state = mounted.get(node);
          if (!state) continue;
          const { name } = state;
          if (attributeName === 'aria-hidden') {
            // The automatic filter writes aria-hidden itself. Only the manual
            // filter reads it as input, without writing it back.
            if (name === 'command' && node.dataset.filter === 'manual' &&
                start.matches('[role="menuitem"]')) changed.add(node);
          } else if (bindingSelectors[name] || (refreshable.has(name) && node.refresh)) {
            changed.add(node);
          }
        }
      }

      for (const node of changed) {
        const state = mounted.get(node);
        if (!state) continue;
        const { name, nodes } = state;
        const nextNodes = bindings(node, name);
        if (nextNodes.some((bound, i) => bound !== nodes[i])) {
          destroy(node, name);
          if (nextNodes.every(Boolean)) {
            rebind.add(name);
          } else {
            pending.set(node, name);
          }
        } else if (refreshable.has(name) && node.refresh) {
          if (name === 'command') {
            // A reordered result list can otherwise leave the previous
            // active class on an item at a different index.
            nodes[1]?.querySelectorAll('[role="menuitem"].active').forEach((item) => item.classList.remove('active'));
          }
          basecoat.refresh(node);
        }
      }

      if (needsInitAll) {
        basecoat.initAll();
      } else {
        for (const name of rebind) basecoat.init(name);
      }
      for (const node of body.querySelectorAll(`[${componentMarker}]`)) {
        if (typeof node._destroy === 'function' && !mounted.has(node)) {
          track(node, node.dataset.basecoatComponent);
        }
      }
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
    for (const node of body.querySelectorAll(`[${componentMarker}]`)) {
      if (typeof node._destroy === 'function' && !mounted.has(node)) {
        track(node, node.dataset.basecoatComponent);
      }
    }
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
