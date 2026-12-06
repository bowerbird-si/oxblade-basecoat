import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import nunjucks from 'nunjucks';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const basecoatDir = process.env.BASECOAT_DIR;
if (!basecoatDir) {
  console.error('Set BASECOAT_DIR to a Basecoat 1.3.0 checkout (tag 1.3.0, commit 90f3646482571326725038cc93f5ab7c9feb02af).');
  process.exit(1);
}

const templatesDir = path.join(basecoatDir, 'src', 'templates', 'nunjucks');
const outDir = path.join(__dirname, 'nunjucks');
fs.mkdirSync(outDir, { recursive: true });

const env = new nunjucks.Environment(new nunjucks.FileSystemLoader(templatesDir), {
  autoescape: true,
  trimBlocks: false,
  lstripBlocks: false,
});

function renderCase(file, macroCall, context = {}, callerBody = null) {
  const tpl = callerBody !== null
    ? `{% from "${file}" import ${macroCall.name} %}{% call ${macroCall.expr} %}${callerBody}{% endcall %}`
    : `{% from "${file}" import ${macroCall.name} %}{{ ${macroCall.expr} }}`;
  return env.renderString(tpl, context).trim();
}

const suites = {
  combobox: {
    upstream: 'src/templates/nunjucks/combobox.njk',
    macro: 'combobox',
    cases: [
      {
        id: 'single-basic',
        input: { id: 'fruit-combo', name: 'fruit', placeholder: 'Choose a fruit', selected: 'apple' },
        caller: '<div role="option" data-value="apple">Apple</div><div role="option" data-value="banana">Banana</div>',
        html: renderCase(
          'combobox.njk',
          { name: 'combobox', expr: 'combobox(id=id, name=name, placeholder=placeholder, selected=selected)' },
          { id: 'fruit-combo', name: 'fruit', placeholder: 'Choose a fruit', selected: 'apple' },
          '<div role="option" data-value="apple">Apple</div><div role="option" data-value="banana">Banana</div>',
        ),
      },
      {
        id: 'single-clear-auto-highlight',
        input: {
          id: 'owner-combo',
          name: 'owner',
          placeholder: 'Assign owner',
          clear: true,
          auto_highlight: true,
          main_attrs: { class: 'w-64', 'data-testid': 'owner-box' },
        },
        caller: '<div role="option" data-value="u1">Jane Van Placeholder</div>',
        html: renderCase(
          'combobox.njk',
          { name: 'combobox', expr: 'combobox(id=id, name=name, placeholder=placeholder, clear=clear, auto_highlight=auto_highlight, main_attrs=main_attrs)' },
          { id: 'owner-combo', name: 'owner', placeholder: 'Assign owner', clear: true, auto_highlight: true, main_attrs: { class: 'w-64', 'data-testid': 'owner-box' } },
          '<div role="option" data-value="u1">Jane Van Placeholder</div>',
        ),
      },
      {
        id: 'multiple-close-on-select',
        input: {
          id: 'tags-combo',
          name: 'tags',
          multiple: true,
          close_on_select: true,
          selected: ['rust', 'blade'],
          placeholder: 'Add tags',
        },
        caller: '<div role="option" data-value="rust">Rust</div><div role="option" data-value="blade">Blade</div>',
        html: renderCase(
          'combobox.njk',
          { name: 'combobox', expr: 'combobox(id=id, name=name, multiple=multiple, close_on_select=close_on_select, selected=selected, placeholder=placeholder)' },
          { id: 'tags-combo', name: 'tags', multiple: true, close_on_select: true, selected: ['rust', 'blade'], placeholder: 'Add tags' },
          '<div role="option" data-value="rust">Rust</div><div role="option" data-value="blade">Blade</div>',
        ),
      },
    ],
  },

  command: {
    upstream: 'src/templates/nunjucks/command.njk',
    macro: 'command',
    cases: [
      {
        id: 'grouped-items',
        input: {
          id: 'cmd-main',
          placeholder: 'Search commands...',
          empty_text: 'Nothing matches.',
          items: [
            {
              type: 'group',
              label: 'Navigation',
              items: [
                { type: 'item', label: 'Dashboard', keywords: 'home overview' },
                { type: 'item', label: 'Settings', attrs: { 'data-shortcut': 'G S' } },
              ],
            },
            { type: 'separator' },
            { type: 'item', label: 'Disabled Action', disabled: true },
          ],
        },
        html: renderCase(
          'command.njk',
          { name: 'command', expr: 'command(id=id, items=items, placeholder=placeholder, empty_text=empty_text)' },
          {
            id: 'cmd-main',
            placeholder: 'Search commands...',
            empty_text: 'Nothing matches.',
            items: [
              {
                type: 'group',
                label: 'Navigation',
                items: [
                  { type: 'item', label: 'Dashboard', keywords: 'home overview' },
                  { type: 'item', label: 'Settings', attrs: { 'data-shortcut': 'G S' } },
                ],
              },
              { type: 'separator' },
              { type: 'item', label: 'Disabled Action', disabled: true },
            ],
          },
        ),
      },
    ],
  },

  command_dialog: {
    upstream: 'src/templates/nunjucks/command.njk',
    macro: 'command_dialog',
    cases: [
      {
        id: 'dialog-basic',
        input: {
          id: 'cmd-palette',
          open: false,
          placeholder: 'Type a command...',
          empty_text: 'No commands found.',
          items: [
            { type: 'item', label: 'New Contact' },
            { type: 'item', label: 'New Deal' },
          ],
        },
        html: renderCase(
          'command.njk',
          { name: 'command_dialog', expr: 'command_dialog(id=id, items=items, placeholder=placeholder, empty_text=empty_text, open=open)' },
          {
            id: 'cmd-palette',
            open: false,
            placeholder: 'Type a command...',
            empty_text: 'No commands found.',
            items: [
              { type: 'item', label: 'New Contact' },
              { type: 'item', label: 'New Deal' },
            ],
          },
        ),
      },
    ],
  },

  dialog: {
    upstream: 'src/templates/nunjucks/dialog.njk',
    macro: 'dialog',
    cases: [
      {
        id: 'full-with-trigger-and-footer',
        input: {
          id: 'edit-profile',
          trigger: 'Edit profile',
          title: 'Edit profile',
          description: 'Update your account details.',
          footer: '<button type="button" class="btn">Save</button>',
          trigger_attrs: { class: 'btn', 'data-variant': 'outline' },
          header_attrs: { 'data-section': 'hdr' },
          body_attrs: { class: 'space-y-4' },
          footer_attrs: { class: 'gap-2' },
          close_button: true,
          close_on_overlay_click: true,
        },
        caller: '<p>Profile fields</p>',
        html: renderCase(
          'dialog.njk',
          {
            name: 'dialog',
            expr: 'dialog(id=id, trigger=trigger, title=title, description=description, footer=footer, trigger_attrs=trigger_attrs, header_attrs=header_attrs, body_attrs=body_attrs, footer_attrs=footer_attrs, close_button=close_button, close_on_overlay_click=close_on_overlay_click)',
          },
          {
            id: 'edit-profile',
            trigger: 'Edit profile',
            title: 'Edit profile',
            description: 'Update your account details.',
            footer: '<button type="button" class="btn">Save</button>',
            trigger_attrs: { class: 'btn', 'data-variant': 'outline' },
            header_attrs: { 'data-section': 'hdr' },
            body_attrs: { class: 'space-y-4' },
            footer_attrs: { class: 'gap-2' },
            close_button: true,
            close_on_overlay_click: true,
          },
          '<p>Profile fields</p>',
        ),
      },
      {
        id: 'open-no-overlay-close',
        input: {
          id: 'locked-modal',
          title: 'Confirm deletion',
          open: true,
          close_button: false,
          close_on_overlay_click: false,
        },
        caller: '<p>Are you sure?</p>',
        html: renderCase(
          'dialog.njk',
          {
            name: 'dialog',
            expr: 'dialog(id=id, title=title, open=open, close_button=close_button, close_on_overlay_click=close_on_overlay_click)',
          },
          {
            id: 'locked-modal',
            title: 'Confirm deletion',
            open: true,
            close_button: false,
            close_on_overlay_click: false,
          },
          '<p>Are you sure?</p>',
        ),
      },
    ],
  },

  dropdown_menu: {
    upstream: 'src/templates/nunjucks/dropdown-menu.njk',
    macro: 'dropdown_menu',
    cases: [
      {
        id: 'grouped-actions',
        input: {
          id: 'row-menu',
          trigger: 'Actions',
          trigger_attrs: { class: 'btn', 'data-variant': 'outline' },
          popover_attrs: { 'data-align': 'end' },
          items: [
            {
              type: 'group',
              label: 'Account',
              items: [
                { type: 'item', label: 'Profile' },
                { type: 'item', label: 'Billing' },
              ],
            },
            { type: 'separator' },
            { type: 'item', label: 'Archive', attrs: { 'aria-disabled': 'true' } },
          ],
        },
        html: renderCase(
          'dropdown-menu.njk',
          {
            name: 'dropdown_menu',
            expr: 'dropdown_menu(trigger=trigger, id=id, items=items, trigger_attrs=trigger_attrs, popover_attrs=popover_attrs)',
          },
          {
            id: 'row-menu',
            trigger: 'Actions',
            trigger_attrs: { class: 'btn', 'data-variant': 'outline' },
            popover_attrs: { 'data-align': 'end' },
            items: [
              {
                type: 'group',
                label: 'Account',
                items: [
                  { type: 'item', label: 'Profile' },
                  { type: 'item', label: 'Billing' },
                ],
              },
              { type: 'separator' },
              { type: 'item', label: 'Archive', attrs: { 'aria-disabled': 'true' } },
            ],
          },
        ),
      },
    ],
  },

  popover: {
    upstream: 'src/templates/nunjucks/popover.njk',
    macro: 'popover',
    cases: [
      {
        id: 'basic',
        input: {
          id: 'columns-pop',
          trigger: 'Columns',
          trigger_attrs: { class: 'btn', 'data-variant': 'outline' },
          popover_attrs: { 'data-side': 'bottom', 'data-align': 'end', class: 'w-72' },
        },
        caller: '<p>Toggle visible columns</p>',
        html: renderCase(
          'popover.njk',
          { name: 'popover', expr: 'popover(trigger=trigger, id=id, trigger_attrs=trigger_attrs, popover_attrs=popover_attrs)' },
          {
            id: 'columns-pop',
            trigger: 'Columns',
            trigger_attrs: { class: 'btn', 'data-variant': 'outline' },
            popover_attrs: { 'data-side': 'bottom', 'data-align': 'end', class: 'w-72' },
          },
          '<p>Toggle visible columns</p>',
        ),
      },
    ],
  },

  select: {
    upstream: 'src/templates/nunjucks/select.njk',
    macro: 'select',
    cases: [
      {
        id: 'single-grouped',
        input: {
          id: 'stage-select',
          name: 'stage',
          selected: 'qualified',
          placeholder: 'Select a stage',
          items: [
            {
              type: 'group',
              label: 'Pipeline',
              items: [
                { type: 'item', value: 'new', label: 'New' },
                { type: 'item', value: 'qualified', label: 'Qualified' },
              ],
            },
            { type: 'separator' },
            { type: 'item', value: 'won', label: 'Won' },
          ],
        },
        html: renderCase(
          'select.njk',
          { name: 'select', expr: 'select(id=id, name=name, selected=selected, placeholder=placeholder, items=items)' },
          {
            id: 'stage-select',
            name: 'stage',
            selected: 'qualified',
            placeholder: 'Select a stage',
            items: [
              {
                type: 'group',
                label: 'Pipeline',
                items: [
                  { type: 'item', value: 'new', label: 'New' },
                  { type: 'item', value: 'qualified', label: 'Qualified' },
                ],
              },
              { type: 'separator' },
              { type: 'item', value: 'won', label: 'Won' },
            ],
          },
        ),
      },
      {
        id: 'multiple-select',
        input: {
          id: 'roles-select',
          name: 'roles',
          multiple: true,
          close_on_select: true,
          selected: ['editor', 'reviewer'],
          items: [
            { type: 'item', value: 'admin', label: 'Admin' },
            { type: 'item', value: 'editor', label: 'Editor' },
            { type: 'item', value: 'reviewer', label: 'Reviewer' },
          ],
        },
        html: renderCase(
          'select.njk',
          { name: 'select', expr: 'select(id=id, name=name, multiple=multiple, close_on_select=close_on_select, selected=selected, items=items)' },
          {
            id: 'roles-select',
            name: 'roles',
            multiple: true,
            close_on_select: true,
            selected: ['editor', 'reviewer'],
            items: [
              { type: 'item', value: 'admin', label: 'Admin' },
              { type: 'item', value: 'editor', label: 'Editor' },
              { type: 'item', value: 'reviewer', label: 'Reviewer' },
            ],
          },
        ),
      },
    ],
  },

  sidebar: {
    upstream: 'src/templates/nunjucks/sidebar.njk',
    macro: 'sidebar',
    cases: [
      {
        id: 'full-nav',
        input: {
          id: 'app-sidebar',
          label: 'Primary navigation',
          open: true,
          side: 'left',
          header: '<span>Workspace</span>',
          footer: '<span>v1.0</span>',
          content_attrs: { class: 'scrollbar' },
          menu: [
            {
              type: 'group',
              label: 'Main',
              items: [
                { type: 'item', label: 'Leads', url: '/leads', current: true },
                {
                  type: 'submenu',
                  label: 'Settings',
                  open: true,
                  items: [
                    { type: 'item', label: 'Users', url: '/settings/users' },
                  ],
                },
              ],
            },
            { type: 'separator' },
            { type: 'item', label: 'Help', url: '/help' },
          ],
        },
        html: renderCase(
          'sidebar.njk',
          { name: 'sidebar', expr: 'sidebar(id=id, label=label, open=open, side=side, header=header, footer=footer, menu=menu, content_attrs=content_attrs)' },
          {
            id: 'app-sidebar',
            label: 'Primary navigation',
            open: true,
            side: 'left',
            header: '<span>Workspace</span>',
            footer: '<span>v1.0</span>',
            content_attrs: { class: 'scrollbar' },
            menu: [
              {
                type: 'group',
                label: 'Main',
                items: [
                  { type: 'item', label: 'Leads', url: '/leads', current: true },
                  {
                    type: 'submenu',
                    label: 'Settings',
                    open: true,
                    items: [
                      { type: 'item', label: 'Users', url: '/settings/users' },
                    ],
                  },
                ],
              },
              { type: 'separator' },
              { type: 'item', label: 'Help', url: '/help' },
            ],
          },
        ),
      },
    ],
  },

  tabs: {
    upstream: 'src/templates/nunjucks/tabs.njk',
    macro: 'tabs',
    cases: [
      {
        id: 'basic-and-disabled',
        input: {
          id: 'lead-tabs',
          default_tab_index: 2,
          tablist_attrs: { 'data-variant': 'line' },
          tabsets: [
            { tab: 'Overview', panel: 'Overview body', tab_attrs: { 'data-tab': 'overview' }, panel_attrs: { class: 'pt-4' } },
            { tab: 'Activity', panel: 'Activity body' },
            { tab: 'Archived', panel: 'Archived body', tab_attrs: { disabled: true } },
          ],
        },
        html: renderCase(
          'tabs.njk',
          { name: 'tabs', expr: 'tabs(id=id, tabsets=tabsets, tablist_attrs=tablist_attrs, default_tab_index=default_tab_index)' },
          {
            id: 'lead-tabs',
            default_tab_index: 2,
            tablist_attrs: { 'data-variant': 'line' },
            tabsets: [
              { tab: 'Overview', panel: 'Overview body', tab_attrs: { 'data-tab': 'overview' }, panel_attrs: { class: 'pt-4' } },
              { tab: 'Activity', panel: 'Activity body' },
              { tab: 'Archived', panel: 'Archived body', tab_attrs: { disabled: true } },
            ],
          },
        ),
      },
      {
        id: 'empty-panel-edge',
        input: {
          id: 'empty-panel-tabs',
          default_tab_index: 1,
          tabsets: [
            { tab: 'Details', panel: 'Details body' },
            { tab: 'Notes Only' },
          ],
        },
        html: renderCase(
          'tabs.njk',
          { name: 'tabs', expr: 'tabs(id=id, tabsets=tabsets, default_tab_index=default_tab_index)' },
          {
            id: 'empty-panel-tabs',
            default_tab_index: 1,
            tabsets: [
              { tab: 'Details', panel: 'Details body' },
              { tab: 'Notes Only' },
            ],
          },
        ),
      },
    ],
  },

  toaster: {
    upstream: 'src/templates/nunjucks/toast.njk',
    macro: 'toaster',
    cases: [
      {
        id: 'multiple-toasts',
        input: {
          id: 'toaster',
          attrs: { 'data-align': 'end' },
          toasts: [
            { category: 'success', title: 'Saved', description: 'Record updated.' },
            { category: 'error', title: 'Failed', description: 'Validation failed.', duration: 6000 },
          ],
        },
        html: renderCase(
          'toast.njk',
          { name: 'toaster', expr: 'toaster(id=id, toasts=toasts, attrs=attrs)' },
          {
            id: 'toaster',
            attrs: { 'data-align': 'end' },
            toasts: [
              { category: 'success', title: 'Saved', description: 'Record updated.' },
              { category: 'error', title: 'Failed', description: 'Validation failed.', duration: 6000 },
            ],
          },
        ),
      },
    ],
  },

  toast: {
    upstream: 'src/templates/nunjucks/toast.njk',
    macro: 'toast',
    cases: [
      {
        id: 'warning-with-action-and-cancel',
        input: {
          category: 'warning',
          title: 'Unsaved changes',
          description: 'Save before leaving.',
          action: { label: 'Review', href: '/review' },
          cancel: { label: 'Dismiss' },
          duration: 5000,
          close_button: true,
        },
        html: renderCase(
          'toast.njk',
          { name: 'toast', expr: 'toast(category=category, title=title, description=description, action=action, cancel=cancel, duration=duration, close_button=close_button)' },
          {
            category: 'warning',
            title: 'Unsaved changes',
            description: 'Save before leaving.',
            action: { label: 'Review', href: '/review' },
            cancel: { label: 'Dismiss' },
            duration: 5000,
            close_button: true,
          },
        ),
      },
    ],
  },
};

for (const [name, suite] of Object.entries(suites)) {
  const payload = {
    basecoat_version: '1.3.0',
    basecoat_commit: '90f3646482571326725038cc93f5ab7c9feb02af',
    nunjucks_version: '3.2.4',
    ...suite,
  };
  fs.writeFileSync(path.join(outDir, `${name}.json`), JSON.stringify(payload, null, 2) + '\n');
}

console.log(`Generated ${Object.keys(suites).length} Nunjucks oracle fixture files in ${outDir}`);
