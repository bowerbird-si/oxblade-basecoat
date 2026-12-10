// Run with CHROMIUM=/path/to/chromium node scripts/test-companion.mjs.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const assets = new URL('../crates/oxblade-basecoat/resources/assets/js/', import.meta.url);

async function smoke() {
  const check = (condition, message) => { if (!condition) throw new Error(message); };
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  const key = (node, key) => node.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));
  const command = document.querySelector('#manual .command');
  let input = command.querySelector('input');
  let menu = command.querySelector('[role=menu]');
  const initialInput = input;
  input.value = 'fu';
  input.dispatchEvent(new Event('input'));
  check(!menu.firstElementChild.hasAttribute('aria-hidden'), 'manual filter hid a ranked result');
  const automatic = document.querySelector('#automatic input');
  automatic.value = 'fu';
  automatic.dispatchEvent(new Event('input'));
  check(document.querySelector('#automatic [role=menuitem]').getAttribute('aria-hidden') === 'true',
    'default filter did not hide the nonmatch');

  command.removeAttribute('data-command-initialized');
  command.removeAttribute('data-basecoat-component');
  menu.innerHTML = '<button role="menuitem" id="hidden-result" aria-hidden="true">Hidden</button>' +
    '<button role="menuitem" id="ranked">Recently visited</button>';
  await settle();
  check(command.dataset.basecoatComponent === 'command', 'morph lost the controller marker');
  check(input.getAttribute('aria-activedescendant') === 'ranked', 'command cached pre-morph results');
  let activations = 0;
  menu.lastElementChild.addEventListener('click', () => activations++);
  key(input, 'Enter');
  check(activations === 1, 'Enter did not activate one fresh result');

  input = initialInput.cloneNode();
  input.removeAttribute('aria-activedescendant');
  initialInput.replaceWith(input);
  await settle();
  key(initialInput, 'Enter');
  check(activations === 1, 'detached input kept a listener');
  key(input, 'Enter');
  check(activations === 2, 'replacement input did not get exactly one listener');

  const dropdown = document.querySelector('.dropdown-menu');
  const checkbox = dropdown.querySelector('[role=menuitemcheckbox]');
  dropdown.removeAttribute('data-dropdown-menu-initialized');
  dropdown.removeAttribute('data-basecoat-component');
  checkbox.textContent = 'New label';
  let trigger = dropdown.querySelector('button');
  const initialTrigger = trigger;
  trigger = trigger.cloneNode(true);
  initialTrigger.replaceWith(trigger);
  await settle();
  initialTrigger.click();
  check(trigger.getAttribute('aria-expanded') === 'false', 'detached dropdown trigger kept a listener');
  trigger.click();
  check(trigger.getAttribute('aria-expanded') === 'true', 'dropdown trigger did not rebind exactly once');
  check(checkbox.getAttribute('aria-checked') === 'true', 'refresh lost the checked state');
  checkbox.click();
  check(checkbox.getAttribute('aria-checked') === 'false', 'checkbox toggled more or less than once');

  // CharacterData edit in place inside an active automatic command filter must refresh visibility.
  const autoItem = document.querySelector('#automatic [role=menuitem]');
  check(autoItem.getAttribute('aria-hidden') === 'true', 'automatic item should start hidden for fu');
  autoItem.firstChild.data = 'future';
  await settle();
  check(autoItem.getAttribute('aria-hidden') === 'false', 'characterData update inside command item did not refresh filter');

  // Foreign element with its own _destroy must never be torn down by the companion.
  const foreign = document.createElement('div');
  let foreignDestroyed = 0;
  foreign._destroy = () => { foreignDestroyed++; };
  document.body.appendChild(foreign);
  await settle();
  foreign.remove();
  await settle();
  check(foreignDestroyed === 0 && typeof foreign._destroy === 'function', 'companion touched a foreign _destroy method');

  // Inserting a select with data-placeholder must not enter a refresh loop.
  const placeholderSelect = document.createElement('div');
  placeholderSelect.className = 'select';
  placeholderSelect.dataset.placeholder = 'Pick';
  placeholderSelect.innerHTML = '<button type="button" aria-haspopup="listbox" aria-expanded="false"><span></span></button>' +
    '<div data-popover aria-hidden="true"><div role="listbox"><div role="option" data-value="a">Alpha</div></div></div>' +
    '<input type="hidden" value="">';
  document.body.appendChild(placeholderSelect);
  await settle();
  let placeholderRefreshes = 0;
  const origSelectRefresh = placeholderSelect.refresh.bind(placeholderSelect);
  placeholderSelect.refresh = () => { placeholderRefreshes++; origSelectRefresh(); };
  placeholderSelect.querySelector('span').textContent = 'Pick';
  await settle();
  await settle();
  check(placeholderRefreshes === 0, 'placeholder select entered an automatic refresh loop');
  placeholderSelect.remove();
  await settle();

  const tabs = document.querySelector('.tabs');
  const tablist = tabs.querySelector('[role=tablist]');
  tablist.innerHTML = '<button role="tab" aria-controls="panel">New tab</button>';
  await settle();
  check(tablist.firstElementChild.getAttribute('aria-selected') === 'true', 'tabs cached a replaced tab');

  // Two-update control replacement: remove the command input and dropdown trigger
  // in update 1, then insert replacements in update 2.
  const header = command.querySelector('header');
  const removedInput = command.querySelector('input');
  removedInput.remove();
  await settle();
  const delayedInput = document.createElement('input');
  header.appendChild(delayedInput);
  await settle();
  key(delayedInput, 'Enter');
  check(activations === 3, 'two-update command input replacement did not rebind');

  const removedTrigger = dropdown.querySelector('button');
  removedTrigger.remove();
  await settle();
  const delayedTrigger = document.createElement('button');
  delayedTrigger.textContent = 'Menu';
  dropdown.prepend(delayedTrigger);
  await settle();
  delayedTrigger.click();
  check(delayedTrigger.getAttribute('aria-expanded') === 'true', 'two-update dropdown trigger did not rebind');

  // Morphed select: stripping runtime markers must restore them so removal runs _destroy.
  const select = document.querySelector('.select');
  check(select && typeof select._destroy === 'function', 'select did not initialize');
  let selectDestroyed = 0;
  const origSelectDestroy = select._destroy.bind(select);
  select._destroy = () => { selectDestroyed++; origSelectDestroy(); };
  select.removeAttribute('data-select-initialized');
  select.removeAttribute('data-basecoat-component');
  await settle();
  check(select.dataset.basecoatComponent === 'select', 'morph lost select controller marker');
  check(select.hasAttribute('data-select-initialized'), 'morph lost select initialized marker');
  select.remove();
  await settle();
  check(selectDestroyed === 1, 'removed morphed select leaked its controller');

  // Capture outerHTML of initialized controls to simulate wire:navigate history Back/Forward restore.
  const cachedPageHtml = document.body.innerHTML;
  check(cachedPageHtml.includes('data-command-initialized'), 'cached snapshot missing command marker');
  check(cachedPageHtml.includes('data-dropdown-menu-initialized'), 'cached snapshot missing dropdown marker');
  check(cachedPageHtml.includes('data-tabs-initialized'), 'cached snapshot missing tabs marker');

  const oldBody = document.body;
  const newBody = document.createElement('body');
  newBody.innerHTML = '<aside class="sidebar" data-initial-open="false"><nav></nav></aside>' +
    '<dialog class="drawer" id="drawer" data-bc-backdrop-close><div></div></dialog>' +
    '<button id="open" data-bc-dialog-open="drawer">Open</button><ol id="toaster"></ol>';
  oldBody.replaceWith(newBody);
  document.dispatchEvent(new Event('livewire:navigated'));
  await settle();
  check(!command.refresh && !dropdown.toggle, 'body swap did not destroy old controllers');
  const sidebar = document.querySelector('.sidebar');
  check(sidebar.inert, 'sidebar did not initialize after the body swap');
  sidebar.toggle();
  check(!sidebar.inert, 'sidebar toggle broke after navigation');
  const drawer = document.querySelector('#drawer');
  check(drawer.dataset.drawerInitialized === 'true', 'drawer did not initialize after the body swap');
  document.querySelector('#open').click();
  check(drawer.open, 'delegated dialog opener did not survive navigation');
  document.querySelector('#open').click();
  drawer.dispatchEvent(new Event('cancel', { cancelable: true }));
  check(!drawer.open, 'drawer cancel did not close');
  const toaster = document.querySelector('#toaster');
  const toast = toaster.toast({ title: 'Ready', duration: -1 });
  check(toast.isConnected, 'toaster was not live after navigation');
  toast.querySelector('button').click();
  check(toast.getAttribute('aria-hidden') === 'true', 'toast dismiss was not wired');

  newBody.insertAdjacentHTML('beforeend', '<aside class="sidebar"><nav></nav></aside>');
  await settle();
  check(typeof newBody.lastElementChild.toggle === 'function', 'observer stayed on the old body');

  // Simulate Back/Forward navigation restoring cached outerHTML carrying stale initialized markers,
  // while keeping a persisted live sidebar element intact.
  const restoredBody = document.createElement('body');
  restoredBody.innerHTML = cachedPageHtml;
  restoredBody.appendChild(sidebar);
  newBody.replaceWith(restoredBody);
  document.dispatchEvent(new Event('livewire:navigated'));
  await settle();
  check(typeof sidebar.toggle === 'function' && !sidebar.inert, 'persisted sidebar lost state on history restore');
  const restoredCmd = restoredBody.querySelector('#manual .command');
  const restoredInput = restoredCmd.querySelector('input');
  let restoredActivations = 0;
  restoredCmd.querySelector('#ranked').addEventListener('click', () => restoredActivations++);
  key(restoredInput, 'Enter');
  check(restoredActivations === 1, 'restored command from history cache stayed inert');
  const restoredDrop = restoredBody.querySelector('.dropdown-menu');
  const restoredBtn = restoredDrop.querySelector('button');
  restoredBtn.click();
  check(restoredBtn.getAttribute('aria-expanded') === 'true', 'restored dropdown from history cache stayed inert');
  const restoredTabs = restoredBody.querySelector('.tabs');
  check(typeof restoredTabs._destroy === 'function', 'restored tabs from history cache stayed inert');
}

const dir = mkdtempSync(join(tmpdir(), 'oxblade-basecoat-smoke-'));
try {
  for (const [label, files] of [
    ['bundle with minified companion', ['all.min.js', 'oxblade-basecoat.min.js']],
    ['selective modules with source companion', [
      'basecoat.min.js', 'command.min.js', 'dropdown-menu.min.js', 'select.min.js', 'tabs.min.js',
      'sidebar.min.js', 'drawer.min.js', 'toast.min.js', 'oxblade-basecoat.js',
    ]],
  ]) {
    const file = join(dir, 'smoke.html');
    writeFileSync(file, `<!doctype html><meta charset="utf-8">
      <script>window.addEventListener('error', (event) => {
        document.documentElement.dataset.error = event.message;
      });</script>
      ${files.map((name) => `<script defer src="${new URL(name, assets)}"></script>`).join('')}
      <dialog id="manual" class="command-dialog"><div class="command" data-filter="manual">
        <header><input></header><div role="menu"><button role="menuitem">Recently visited</button></div>
      </div></dialog>
      <div id="automatic" class="command">
        <header><input></header><div role="menu"><button role="menuitem">Recently visited</button></div>
      </div>
      <div class="dropdown-menu"><button>Menu</button><div data-popover><div role="menu">
        <button role="menuitemcheckbox" aria-checked="true">Checked</button>
      </div></div></div>
      <div class="select"><button type="button" aria-haspopup="listbox" aria-expanded="false"><span>Pick</span></button>
        <div data-popover aria-hidden="true"><div role="listbox"><div role="option" data-value="a">Alpha</div></div></div>
        <input type="hidden" value=""></div>
      <div class="tabs"><div role="tablist"><button role="tab" aria-controls="panel">Tab</button></div>
        <div id="panel" role="tabpanel"></div></div>
      <script>document.addEventListener('DOMContentLoaded', () => {
        (${smoke})().then(() => document.documentElement.dataset.smoke = 'passed')
          .catch((error) => document.documentElement.dataset.error = error.message);
      });</script>`);
    const run = spawnSync(process.env.CHROMIUM || 'chromium', [
      '--headless', '--disable-gpu', '--allow-file-access-from-files', '--dump-dom',
      '--virtual-time-budget=3000', pathToFileURL(file).href,
    ], { encoding: 'utf8', timeout: 20000 });
    if (run.error) throw run.error;
    assert.equal(run.status, 0, run.stderr);
    assert.doesNotMatch(run.stdout, /<html[^>]*data-error=/);
    assert.match(run.stdout, /<html[^>]*data-smoke="passed"/);
    console.log(`PASS ${label}`);
  }
} finally {
  rmSync(dir, { recursive: true, force: true });
}
