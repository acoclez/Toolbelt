<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { ArrowLeftRight, Camera, Keyboard, LayoutGrid, MousePointerClick, Settings, Video } from '@lucide/svelte'
  import Switch from './lib/Switch.svelte'

  // Ids must match the fields of `Modules` in src-tauri/src/config.rs.
  const modules = [
    { id: 'autoclicker', name: 'Autoclicker', icon: MousePointerClick, desc: 'Clicks repeatedly at a set interval.' },
    { id: 'screenshot', name: 'Screenshot', icon: Camera, desc: 'Capture a region, annotate it, then save or copy it.' },
    { id: 'macros', name: 'Macros', icon: Keyboard, desc: 'Play key sequences or recorded input from a hotkey.' },
    { id: 'recorder', name: 'Recorder', icon: Video, desc: 'Record the screen to MP4.' },
    { id: 'remap', name: 'Remap', icon: ArrowLeftRight, desc: 'Turn one key into another, system-wide.' },
  ]

  let enabled = $state<Record<string, boolean> | null>(null)
  let autostart = $state(false)
  let page = $state('modules')
  let error = $state('')
  const current = $derived(modules.find((m) => m.id === page))

  Promise.all([invoke<{ modules: Record<string, boolean> }>('get_config'), invoke<boolean>('get_autostart')])
    .then(([c, a]) => ((enabled = c.modules), (autostart = a)))
    .catch((e) => (error = String(e)))

  // Calls a backend command and updates local state only if it succeeded.
  async function save(cmd: string, args: Record<string, unknown>, apply: () => void) {
    error = ''
    try {
      await invoke(cmd, args)
      apply()
    } catch (e) {
      error = String(e)
    }
  }

  const navClass = (id: string) =>
    `flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-left hover:bg-black/5 dark:hover:bg-white/5 ${
      page === id ? 'bg-black/10 dark:bg-white/10' : ''
    }`
  const rowClass = 'flex items-center justify-between gap-4 border-b border-neutral-200 py-2.5 dark:border-neutral-800'
</script>

<div class="flex h-screen">
  <nav class="w-44 shrink-0 space-y-0.5 border-r border-neutral-200 bg-neutral-50 p-2 dark:border-neutral-800 dark:bg-neutral-950">
    <button class={navClass('modules')} onclick={() => (page = 'modules')}>
      <LayoutGrid size={16} aria-hidden="true" />Modules
    </button>
    <hr class="my-2 border-neutral-200 dark:border-neutral-800" />
    {#each modules.filter((m) => enabled?.[m.id]) as m (m.id)}
      <button class={navClass(m.id)} onclick={() => (page = m.id)}>
        <m.icon size={16} aria-hidden="true" />{m.name}
      </button>
    {/each}
    <hr class="my-2 border-neutral-200 dark:border-neutral-800" />
    <button class={navClass('general')} onclick={() => (page = 'general')}>
      <Settings size={16} aria-hidden="true" />General
    </button>
  </nav>

  <main class="flex-1 overflow-y-auto px-5 py-4">
    {#if error}<p role="alert" class="mb-3 text-red-600 dark:text-red-400">{error}</p>{/if}

    {#if page === 'modules' && enabled}
      <h1 class="text-[15px] font-medium">Modules</h1>
      <p class="mt-1 text-neutral-500 dark:text-neutral-400">Turned-off modules use no resources and leave the sidebar.</p>
      <div class="mt-2">
        {#each modules as m (m.id)}
          <div class={rowClass}>
            <div class="flex items-center gap-3">
              <m.icon size={18} aria-hidden="true" class="shrink-0 text-neutral-500 dark:text-neutral-400" />
              <div>
                <div>{m.name}</div>
                <div class="text-neutral-500 dark:text-neutral-400">{m.desc}</div>
              </div>
            </div>
            <Switch
              label="Enable {m.name}"
              checked={enabled[m.id]}
              onchange={(v) => save('set_module', { id: m.id, enabled: v }, () => (enabled![m.id] = v))}
            />
          </div>
        {/each}
      </div>
    {:else if current}
      <h1 class="text-[15px] font-medium">{current.name}</h1>
      <p class="mt-1 text-neutral-500 dark:text-neutral-400">{current.desc}</p>
    {:else if page === 'general'}
      <h1 class="text-[15px] font-medium">General</h1>
      <div class="mt-2 {rowClass}">
        <span>Start with Windows</span>
        <Switch
          label="Start with Windows"
          checked={autostart}
          onchange={(v) => save('set_autostart', { enabled: v }, () => (autostart = v))}
        />
      </div>
    {/if}
  </main>
</div>
